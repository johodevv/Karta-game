//! Virtual practice participants. Decisions use only the same private view as a player.
use crate::{
    economy,
    room_game::Game,
    rooms::{self, Command, Error},
};
use serde_json::{Value, json};
use sqlx::{PgPool, Postgres, Row, Transaction};
pub async fn add(
    pool: &PgPool,
    actor: i64,
    code: &str,
    count: usize,
    key: &str,
) -> Result<Value, Error> {
    let mut tx = pool.begin().await?;
    let result = add_in(&mut tx, actor, code, count, key, false).await?;
    tx.commit().await?;
    Ok(result)
}
pub(crate) async fn add_in(
    tx: &mut Transaction<'_, Postgres>,
    actor: i64,
    code: &str,
    count: usize,
    key: &str,
    controller: bool,
) -> Result<Value, Error> {
    if !(1..=10).contains(&count) || !economy::valid_request_key(key) {
        return Err(Error::Invalid);
    }
    let row = sqlx::query("SELECT * FROM mafia.rooms WHERE code=$1 FOR UPDATE")
        .bind(code)
        .fetch_optional(&mut **tx)
        .await?
        .ok_or(Error::NotFound)?;
    if !controller && row.try_get::<i64, _>("owner")? != actor {
        return Err(Error::Owner);
    }
    let operation = format!("robots:{actor}:{key}");
    let payload = json!({"code":code,"count":count});
    if let Some(previous) =
        sqlx::query_scalar::<_, Value>("SELECT payload FROM mafia.operations WHERE id=$1")
            .bind(&operation)
            .fetch_optional(&mut **tx)
            .await?
    {
        if previous != payload {
            return Err(Error::Invalid);
        }
        return rooms::peek_in(tx, actor, code, controller).await;
    }
    if row.try_get::<String, _>("phase")? != "lobby" {
        return Err(Error::Invalid);
    }
    crate::features::require_in(tx, "virtual_players").await?;
    let id: i64 = row.try_get("id")?;
    let (players,virtuals):(i64,i64)=sqlx::query_as("SELECT count(*),count(*) FILTER(WHERE p.is_virtual) FROM mafia.room_members m JOIN mafia.profiles p ON p.telegram_id=m.owner WHERE m.room_id=$1 AND m.active").bind(id).fetch_one(&mut **tx).await?;
    if virtuals + count as i64 > 10
        || players + count as i64 > i64::from(row.try_get::<i32, _>("capacity")?)
    {
        return Err(Error::Occupied);
    }
    // Mark the room before a possible autostart. Practice cannot mint rewards or consume real items.
    sqlx::query("UPDATE mafia.rooms SET practice=true WHERE id=$1")
        .bind(id)
        .execute(&mut **tx)
        .await?;
    for n in 1..=count {
        let robot: i64 = sqlx::query_scalar("SELECT nextval('mafia.virtual_player_ids')")
            .fetch_one(&mut **tx)
            .await?;
        sqlx::query(
            "INSERT INTO mafia.profiles(telegram_id,display_name,is_virtual) VALUES($1,$2,true)",
        )
        .bind(robot)
        .bind(format!("Bot {}", virtuals + n as i64))
        .execute(&mut **tx)
        .await?;
        rooms::join_in(tx, robot, code).await?;
    }
    sqlx::query("INSERT INTO mafia.operations(id,owner,request_key,kind,payload,result) VALUES($1,$2,$3,'virtual_players',$4,$5)").bind(operation).bind(actor).bind(key).bind(payload).bind(json!({"added":count})).execute(&mut **tx).await?;
    rooms::peek_in(tx, actor, code, controller).await
}
fn choice(view: &Value, actor: i64) -> Option<Command> {
    let revision = view["revision"].as_u64()?;
    let mut command = Command {
        revision,
        action: "skip".into(),
        target: None,
        cave: None,
        item: None,
        card: None,
    };
    if view["mode"] == "bunker" && view["phase"] == "reveal" && view["can_reveal"] == true {
        let cards = view["own_cards"]
            .as_array()?
            .iter()
            .filter(|c| c["revealed"] == false)
            .collect::<Vec<_>>();
        let card = cards.get(rand::random_range(0..cards.len().max(1)))?;
        command.action = "reveal".into();
        command.card = Some(card["code"].as_str()?.into());
        return Some(command);
    }
    let actions = view["actions"]
        .as_array()?
        .iter()
        .filter_map(|a| a["code"].as_str())
        .filter(|a| !["skip", "trade", "unlock", "hack_lock", "shoot"].contains(a))
        .collect::<Vec<_>>();
    let action = actions.get(rand::random_range(0..actions.len().max(1)))?;
    command.action = (*action).into();
    if *action == "mine" {
        command.cave = Some(rand::random_range(0..9));
        return Some(command);
    }
    if ["hack_observe", "forgive"].contains(action) {
        return Some(command);
    }
    let teammates = view["teammates"].as_array().cloned().unwrap_or_default();
    let candidates = view["players"]
        .as_array()?
        .iter()
        .filter(|p| p["alive"] != false)
        .filter_map(|p| {
            let id = p["id"].as_str()?.parse::<i64>().ok()?;
            if id == actor
                || (["attack", "vote"].contains(action)
                    && teammates
                        .iter()
                        .any(|t| t.as_str() == Some(p["id"].as_str().unwrap_or(""))))
            {
                None
            } else {
                Some(id)
            }
        })
        .collect::<Vec<_>>();
    command.target = Some(*candidates.get(rand::random_range(0..candidates.len().max(1)))?);
    Some(command)
}
pub async fn tick_one(pool: &PgPool) -> Result<bool, Error> {
    tick_selected(pool, None).await
}
pub async fn tick_room(pool: &PgPool, code: &str) -> Result<bool, Error> {
    tick_selected(pool, Some(code)).await
}
async fn tick_selected(pool: &PgPool, selected: Option<&str>) -> Result<bool, Error> {
    let mut tx = pool.begin().await?;
    let Some(row)=sqlx::query("SELECT r.id,r.code,r.mode,r.snapshot,m.owner FROM mafia.rooms r JOIN mafia.room_members m ON m.room_id=r.id JOIN mafia.profiles p ON p.telegram_id=m.owner WHERE p.is_virtual AND m.active AND r.phase NOT IN ('lobby','finished','cancelled') AND r.deadline>$1 AND ($2::text IS NULL OR r.code=$2) AND NOT EXISTS(SELECT 1 FROM mafia.robot_turns t WHERE t.room_id=r.id AND t.owner=m.owner AND t.revision=(r.snapshot->>'revision')::bigint) ORDER BY r.id,m.owner LIMIT 1 FOR UPDATE OF r SKIP LOCKED").bind(crate::auth::unix_now()).bind(selected).fetch_optional(&mut *tx).await? else{return Ok(false);};
    let id: i64 = row.try_get("id")?;
    let actor: i64 = row.try_get("owner")?;
    let code: String = row.try_get("code")?;
    let mode: String = row.try_get("mode")?;
    let game = Game::restore(&mode, row.try_get("snapshot")?)?;
    sqlx::query("INSERT INTO mafia.robot_turns(room_id,owner,revision) VALUES($1,$2,$3) ON CONFLICT DO NOTHING").bind(id).bind(actor).bind(game.revision as i64).execute(&mut *tx).await?;
    let view = rooms::peek_in(&mut tx, actor, &code, false).await?;
    if let Some(command) = choice(&view, actor) {
        sqlx::query("SAVEPOINT virtual_action")
            .execute(&mut *tx)
            .await?;
        if let Err(error) = rooms::action_in(&mut tx, actor, &code, command, false).await {
            sqlx::query("ROLLBACK TO SAVEPOINT virtual_action")
                .execute(&mut *tx)
                .await?;
            if matches!(
                error,
                Error::Database | Error::Economy(crate::economy::EconomyError::Database)
            ) {
                return Err(error);
            }
            // Unsupported/blocked decisions become an explicit pass; the engine remains authoritative.
            if mode == "mafia" {
                let pass = Command {
                    revision: game.revision,
                    action: "skip".into(),
                    target: None,
                    cave: None,
                    item: None,
                    card: None,
                };
                let _ = rooms::action_in(&mut tx, actor, &code, pass, false).await;
            }
        }
    }
    tx.commit().await?;
    Ok(true)
}
