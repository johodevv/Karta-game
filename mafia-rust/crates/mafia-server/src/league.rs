//! Counted game results are immutable inputs to seasons, families, and payouts.
use crate::{
    auth::unix_now,
    economy::{self, EconomyError},
    settings,
};
use mafia_core::shop::Currency;
use serde_json::{Value, json};
use sqlx::{PgPool, Postgres, Row, Transaction, postgres::PgRow};

pub async fn season(tx: &mut Transaction<'_, Postgres>) -> Result<PgRow, EconomyError> {
    if let Some(row) =
        sqlx::query("SELECT * FROM mafia.seasons WHERE active AND starts_at<=$1 AND ends_at>$1")
            .bind(unix_now())
            .fetch_optional(&mut **tx)
            .await?
    {
        return Ok(row);
    }
    sqlx::query("SELECT pg_advisory_xact_lock(716394206)")
        .execute(&mut **tx)
        .await?;
    if let Some(row) =
        sqlx::query("SELECT * FROM mafia.seasons WHERE active AND starts_at<=$1 AND ends_at>$1")
            .bind(unix_now())
            .fetch_optional(&mut **tx)
            .await?
    {
        return Ok(row);
    }
    let config = settings::social(tx).await?;
    let now = unix_now();
    let end: Option<i64> = sqlx::query_scalar("SELECT max(ends_at) FROM mafia.seasons")
        .fetch_one(&mut **tx)
        .await?;
    let today:i64=sqlx::query_scalar("SELECT extract(epoch FROM (date_trunc('day',now() AT TIME ZONE 'Asia/Tashkent') AT TIME ZONE 'Asia/Tashkent'))::bigint").fetch_one(&mut **tx).await?;
    let duration = config.season_days * 86400;
    let start = end
        .map(|end| {
            if end <= now {
                end + ((now - end) / duration) * duration
            } else {
                today
            }
        })
        .unwrap_or(today);
    sqlx::query("UPDATE mafia.seasons SET active=false WHERE active")
        .execute(&mut **tx)
        .await?;
    Ok(sqlx::query("INSERT INTO mafia.seasons(name,starts_at,ends_at) VALUES ('Shahar ligasi',$1,$2) RETURNING *").bind(start).bind(start+duration).fetch_one(&mut **tx).await?)
}
/// The caller already holds the full game's participant locks. A family_id is
/// captured at this moment, so leaving later cannot move earned points.
pub async fn record(
    tx: &mut Transaction<'_, Postgres>,
    room: i64,
    owner: i64,
    mode: &str,
    won: bool,
    counted: bool,
) -> Result<(), EconomyError> {
    let config = settings::social(tx).await?;
    if !config.league_enabled {
        return Ok(());
    }
    let season_id: i64 = season(tx).await?.try_get("id")?;
    sqlx::query("INSERT INTO mafia.game_results(room_id,owner,mode,won,counted,season_id,family_id,group_chat_id,finished_at) SELECT $1,$2,$3,$4,$5,$6,(SELECT family_id FROM mafia.family_members WHERE owner=$2),(SELECT group_chat_id FROM mafia.rooms WHERE id=$1),$7 ON CONFLICT(room_id,owner) DO NOTHING").bind(room).bind(owner).bind(mode).bind(won).bind(counted).bind(season_id).bind(unix_now()).execute(&mut **tx).await?;
    Ok(())
}
async fn progress(
    tx: &mut Transaction<'_, Postgres>,
    owner: i64,
    season_id: i64,
) -> Result<(i64, i64, i64), EconomyError> {
    let r=sqlx::query("SELECT count(*) AS played,count(*) FILTER(WHERE won) AS wins,count(DISTINCT ((to_timestamp(finished_at) AT TIME ZONE 'Asia/Tashkent')::date)) AS days FROM mafia.game_results WHERE owner=$1 AND season_id=$2 AND counted").bind(owner).bind(season_id).fetch_one(&mut **tx).await?;
    Ok((r.try_get("played")?, r.try_get("wins")?, r.try_get("days")?))
}
async fn active_friends(
    tx: &mut Transaction<'_, Postgres>,
    owner: i64,
    season_id: i64,
) -> Result<i64, EconomyError> {
    Ok(sqlx::query_scalar("SELECT count(*) FROM (SELECT p.telegram_id FROM mafia.profiles p JOIN mafia.game_results r ON r.owner=p.telegram_id AND r.counted AND r.season_id=$2 WHERE p.referrer_id=$1 GROUP BY p.telegram_id HAVING count(*)>=3) s").bind(owner).bind(season_id).fetch_one(&mut **tx).await?)
}
fn quests(played: i64, wins: i64, days: i64) -> Value {
    json!([
        {"code":"games_3","label":"3 ta hisoblangan partiya","progress":played,"target":3,"reward_label":"10 SC"},
        {"code":"games_5","label":"5 ta hisoblangan partiya","progress":played,"target":5,"reward_label":"15 SC"},
        {"code":"wins_10","label":"10 ta g‘alaba","progress":wins,"target":10,"reward_label":"35 SC"},
        {"code":"days_15","label":"15 xil kun qatnashish","progress":days,"target":15,"reward_label":"1 kun VIP"}
    ])
}
pub async fn view(pool: &PgPool, owner: i64, tab: &str, q: &str) -> Result<Value, EconomyError> {
    if q.len() > 64 {
        return Err(EconomyError::Invalid);
    }
    let mut tx = pool.begin().await?;
    let config = settings::social(&mut tx).await?;
    if !config.league_enabled {
        return Err(EconomyError::Invalid);
    }
    let s = season(&mut tx).await?;
    let sid: i64 = s.try_get("id")?;
    let period = format!("season:{sid}");
    let mut result = match tab {
        "season" => {
            let (played, wins, days) = progress(&mut tx, owner, sid).await?;
            json!({"played":played,"wins":wins,"days":days,"quests":quests(played,wins,days)})
        }
        "families" => {
            let family=sqlx::query("SELECT f.id,f.name,f.owner,(SELECT count(*) FROM mafia.family_members m WHERE m.family_id=f.id) AS members,(SELECT count(*) FROM mafia.game_results r WHERE r.family_id=f.id AND r.season_id=$2 AND r.counted AND r.won) AS points FROM mafia.families f JOIN mafia.family_members mine ON mine.family_id=f.id WHERE mine.owner=$1 AND f.active").bind(owner).bind(sid).fetch_optional(&mut *tx).await?;
            let family = family.map(|r| family_json(&r)).transpose()?;
            let pattern = format!("%{}%", q.replace(['%', '_', '\\'], ""));
            let rows=sqlx::query("SELECT f.id,f.name,f.owner,(SELECT count(*) FROM mafia.family_members m WHERE m.family_id=f.id) AS members,(SELECT count(*) FROM mafia.game_results r WHERE r.family_id=f.id AND r.season_id=$1 AND r.counted AND r.won) AS points FROM mafia.families f WHERE f.active AND (f.name ILIKE $2 OR f.id::text=$3) ORDER BY points DESC,f.created_at,f.id LIMIT 50").bind(sid).bind(pattern).bind(q).fetch_all(&mut *tx).await?;
            json!({"family":family,"families":rows.iter().map(family_json).collect::<Result<Vec<_>,_>>()?,"capacity":config.family_capacity,"enabled":config.families_enabled})
        }
        "weekly" => {
            let week:i64=sqlx::query_scalar("SELECT extract(epoch FROM (date_trunc('week',now() AT TIME ZONE 'Asia/Tashkent') AT TIME ZONE 'Asia/Tashkent'))::bigint").fetch_one(&mut *tx).await?;
            let rows=sqlx::query("SELECT p.telegram_id,p.display_name,count(*) FILTER(WHERE r.won) AS wins,count(*) AS played,min(r.finished_at) FILTER(WHERE r.won) AS first_win FROM mafia.game_results r JOIN mafia.profiles p ON p.telegram_id=r.owner WHERE r.counted AND r.finished_at>=$1 AND r.finished_at<$2 GROUP BY p.telegram_id HAVING count(*) FILTER(WHERE r.won)>0 ORDER BY wins DESC,played ASC,first_win ASC,p.telegram_id LIMIT 10").bind(week).bind(week+604800).fetch_all(&mut *tx).await?;
            json!({"entries":rows.into_iter().map(|r|Ok::<_,sqlx::Error>(json!({"id":r.try_get::<i64,_>("telegram_id")?.to_string(),"name":r.try_get::<String,_>("display_name")?,"wins":r.try_get::<i64,_>("wins")?,"played":r.try_get::<i64,_>("played")?}))).collect::<Result<Vec<_>,_>>()?,"ends_at":week+604800,"rewards":config.weekly_rewards})
        }
        "referrals" => {
            let n = active_friends(&mut tx, owner, sid).await?;
            json!({"active_friends":n,"quests":[{"code":"referrals_3","progress":n,"target":3,"reward_label":"50 SC"},{"code":"referrals_5","progress":n,"target":5,"reward_label":"1 kun VIP"},{"code":"referrals_10","progress":n,"target":10,"reward_label":"100 SC + Oniks"},{"code":"referrals_25","progress":n,"target":25,"reward_label":"5 kun VIP + Feniks"}]})
        }
        "groups" => {
            let rows=sqlx::query("SELECT r.group_chat_id,count(*) FILTER(WHERE r.won) AS wins,count(DISTINCT r.owner) AS members FROM mafia.game_results r WHERE r.counted AND r.mode='mafia' AND r.season_id=$1 AND r.group_chat_id IS NOT NULL GROUP BY r.group_chat_id HAVING count(DISTINCT r.owner)>=3 ORDER BY wins DESC,members DESC,r.group_chat_id LIMIT 50").bind(sid).fetch_all(&mut *tx).await?;
            json!({"entries":rows.into_iter().map(|r|Ok::<_,sqlx::Error>(json!({"id":r.try_get::<i64,_>("group_chat_id")?.to_string(),"title":format!("Guruh {}",r.try_get::<i64,_>("group_chat_id")?),"wins":r.try_get::<i64,_>("wins")?,"members":r.try_get::<i64,_>("members")?}))).collect::<Result<Vec<_>,_>>()?})
        }
        "decorations" => {
            let p=sqlx::query("SELECT vip_until,vip_permanent,selected_decoration FROM mafia.profiles WHERE telegram_id=$1").bind(owner).fetch_one(&mut *tx).await?;
            let vip = p.try_get::<bool, _>("vip_permanent")?
                || p.try_get::<i64, _>("vip_until")? > unix_now();
            let selected: String = p.try_get("selected_decoration")?;
            let friends = active_friends(&mut tx, owner, sid).await?;
            let unlocked: Vec<String> =
                sqlx::query_scalar("SELECT code FROM mafia.decoration_unlocks WHERE owner=$1")
                    .bind(owner)
                    .fetch_all(&mut *tx)
                    .await?;
            let decorations=[("ordinary","Oddiy",true,"Barcha uchun"),("sultan","Sulton",vip,"VIP"),("ruby","Yoqut",vip,"VIP"),("ice","Muz",vip,"VIP"),("onyx","Oniks",friends>=10||unlocked.iter().any(|v|v=="onyx"),"10 faol do‘st"),("phoenix","Feniks",friends>=25||unlocked.iter().any(|v|v=="phoenix"),"25 faol do‘st")].into_iter().map(|(code,name,available,requirement)|json!({"code":code,"name":name,"available":available,"requirement":requirement,"selected":selected==code})).collect::<Vec<_>>();
            json!({"decorations":decorations})
        }
        _ => return Err(EconomyError::Invalid),
    };
    result["season"] = json!({"id":sid.to_string(),"name":s.try_get::<String,_>("name")?,"starts_at":s.try_get::<i64,_>("starts_at")?,"ends_at":s.try_get::<i64,_>("ends_at")?});
    if let Some(quests) = result.get_mut("quests").and_then(|q| q.as_array_mut()) {
        for quest in quests {
            let code = quest["code"].as_str().ok_or(EconomyError::Invalid)?;
            let claimed:bool=sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM mafia.claims WHERE owner=$1 AND kind=$2 AND period=$3)").bind(owner).bind(code).bind(&period).fetch_one(&mut *tx).await?;
            quest["claimed"] = json!(claimed);
        }
    }
    tx.commit().await?;
    Ok(result)
}
fn family_json(r: &PgRow) -> Result<Value, sqlx::Error> {
    Ok(
        json!({"id":r.try_get::<i64,_>("id")?.to_string(),"name":r.try_get::<String,_>("name")?,"owner":r.try_get::<i64,_>("owner")?.to_string(),"members":r.try_get::<i64,_>("members")?,"points":r.try_get::<i64,_>("points")?}),
    )
}
pub async fn claim(pool: &PgPool, owner: i64, code: &str) -> Result<(), EconomyError> {
    let mut tx = pool.begin().await?;
    crate::features::require_in(&mut tx, "league").await?;
    economy::lock_owners(&mut tx, [owner]).await?;
    if !settings::social(&mut tx).await?.league_enabled {
        return Err(EconomyError::Invalid);
    }
    let sid: i64 = season(&mut tx).await?.try_get("id")?;
    let (played, wins, days) = progress(&mut tx, owner, sid).await?;
    let friends = active_friends(&mut tx, owner, sid).await?;
    let (qualified, sc, vip, decoration) = match code {
        "games_3" => (played >= 3, 10, 0, None),
        "games_5" => (played >= 5, 15, 0, None),
        "wins_10" => (wins >= 10, 35, 0, None),
        "days_15" => (days >= 15, 0, 1, None),
        "referrals_3" => (friends >= 3, 50, 0, None),
        "referrals_5" => (friends >= 5, 0, 1, None),
        "referrals_10" => (friends >= 10, 100, 0, Some("onyx")),
        "referrals_25" => (friends >= 25, 0, 5, Some("phoenix")),
        _ => return Err(EconomyError::Invalid),
    };
    if !qualified {
        return Err(EconomyError::Invalid);
    }
    let period = format!("season:{sid}");
    let operation = format!("league:{sid}:{owner}:{code}");
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM mafia.claims WHERE owner=$1 AND kind=$2 AND period=$3)",
    )
    .bind(owner)
    .bind(code)
    .bind(&period)
    .fetch_one(&mut *tx)
    .await?;
    if exists {
        return Err(EconomyError::Claimed);
    }
    sqlx::query("INSERT INTO mafia.operations(id,owner,request_key,kind,payload,result) VALUES ($1,$2,$3,'league_reward',$4,'{}')").bind(&operation).bind(owner).bind(format!("league:{sid}:{code}")).bind(json!({"season":sid,"quest":code})).execute(&mut *tx).await?;
    sqlx::query("INSERT INTO mafia.claims(owner,kind,period,operation_id) VALUES ($1,$2,$3,$4)")
        .bind(owner)
        .bind(code)
        .bind(period)
        .bind(&operation)
        .execute(&mut *tx)
        .await?;
    if sc > 0 {
        economy::post(
            &mut tx,
            &operation,
            Currency::Sc,
            vec![(Some(owner), sc), (None, -sc)],
        )
        .await?;
    }
    if vip > 0 {
        sqlx::query(
            "UPDATE mafia.profiles SET vip_until=greatest(vip_until,$2)+$3 WHERE telegram_id=$1",
        )
        .bind(owner)
        .bind(unix_now())
        .bind(vip * 86400_i64)
        .execute(&mut *tx)
        .await?;
    }
    if let Some(code) = decoration {
        sqlx::query("INSERT INTO mafia.decoration_unlocks(owner,code) VALUES ($1,$2) ON CONFLICT DO NOTHING").bind(owner).bind(code).execute(&mut *tx).await?;
    }
    economy::refresh_achievements(&mut tx, owner).await?;
    tx.commit().await?;
    Ok(())
}
pub async fn select_decoration(pool: &PgPool, owner: i64, code: &str) -> Result<(), EconomyError> {
    let mut tx = pool.begin().await?;
    crate::features::require_in(&mut tx, "decorations").await?;
    economy::lock_owners(&mut tx, [owner]).await?;
    if !settings::social(&mut tx).await?.league_enabled {
        return Err(EconomyError::Invalid);
    }
    let sid = season(&mut tx).await?.try_get::<i64, _>("id")?;
    let vip: bool = sqlx::query_scalar(
        "SELECT vip_permanent OR vip_until>$2 FROM mafia.profiles WHERE telegram_id=$1",
    )
    .bind(owner)
    .bind(unix_now())
    .fetch_one(&mut *tx)
    .await?;
    let available = match code {
        "ordinary" => true,
        "sultan" | "ruby" | "ice" => vip,
        "onyx" | "phoenix" => {
            let unlocked: bool = sqlx::query_scalar(
                "SELECT EXISTS(SELECT 1 FROM mafia.decoration_unlocks WHERE owner=$1 AND code=$2)",
            )
            .bind(owner)
            .bind(code)
            .fetch_one(&mut *tx)
            .await?;
            unlocked
                || active_friends(&mut tx, owner, sid).await?
                    >= if code == "onyx" { 10 } else { 25 }
        }
        _ => false,
    };
    if !available {
        return Err(EconomyError::Invalid);
    }
    sqlx::query("UPDATE mafia.profiles SET selected_decoration=$2 WHERE telegram_id=$1")
        .bind(owner)
        .bind(code)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(())
}
pub async fn referral_joined(
    tx: &mut Transaction<'_, Postgres>,
    owner: i64,
    friend: i64,
) -> Result<(), EconomyError> {
    if !crate::features::enabled_in(tx, "referrals").await? {
        return Ok(());
    }
    if owner == friend {
        return Err(EconomyError::Invalid);
    }
    economy::lock_owners(tx, [owner]).await?;
    let amount = settings::social(tx).await?.referral_sc;
    if amount == 0 {
        return Ok(());
    }
    let operation = format!("referral:{friend}");
    let inserted=sqlx::query("INSERT INTO mafia.operations(id,owner,request_key,kind,payload,result) VALUES ($1,$2,$1,'referral_reward',$3,'{}') ON CONFLICT DO NOTHING").bind(&operation).bind(owner).bind(json!({"friend":friend.to_string()})).execute(&mut **tx).await?.rows_affected();
    if inserted > 0 {
        economy::post(
            tx,
            &operation,
            Currency::Sc,
            vec![(Some(owner), amount), (None, -amount)],
        )
        .await?;
        economy::refresh_achievements(tx, owner).await?;
    }
    Ok(())
}
pub async fn family_create(pool: &PgPool, owner: i64, name: &str) -> Result<i64, EconomyError> {
    let name = family_name(name)?;
    let mut tx = pool.begin().await?;
    crate::features::require_in(&mut tx, "families").await?;
    economy::lock_owners(&mut tx, [owner]).await?;
    if !settings::social(&mut tx).await?.families_enabled {
        return Err(EconomyError::Invalid);
    }
    let member: bool =
        sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM mafia.family_members WHERE owner=$1)")
            .bind(owner)
            .fetch_one(&mut *tx)
            .await?;
    if member {
        return Err(EconomyError::Invalid);
    }
    let id: i64 =
        sqlx::query_scalar("INSERT INTO mafia.families(name,owner) VALUES ($1,$2) RETURNING id")
            .bind(name)
            .bind(owner)
            .fetch_one(&mut *tx)
            .await?;
    sqlx::query("INSERT INTO mafia.family_members(owner,family_id) VALUES ($1,$2)")
        .bind(owner)
        .bind(id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(id)
}
pub fn family_name(name: &str) -> Result<&str, EconomyError> {
    let name = name.trim();
    if !(2..=32).contains(&name.chars().count()) || name.chars().any(char::is_control) {
        return Err(EconomyError::Invalid);
    }
    Ok(name)
}
pub async fn family_join(pool: &PgPool, owner: i64, family: i64) -> Result<(), EconomyError> {
    let mut tx = pool.begin().await?;
    crate::features::require_in(&mut tx, "families").await?;
    economy::lock_owners(&mut tx, [owner]).await?;
    let cfg = settings::social(&mut tx).await?;
    if !cfg.families_enabled {
        return Err(EconomyError::Invalid);
    }
    let id: Option<i64> =
        sqlx::query_scalar("SELECT id FROM mafia.families WHERE id=$1 AND active FOR UPDATE")
            .bind(family)
            .fetch_optional(&mut *tx)
            .await?;
    if id.is_none() {
        return Err(EconomyError::Invalid);
    }
    let member: bool =
        sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM mafia.family_members WHERE owner=$1)")
            .bind(owner)
            .fetch_one(&mut *tx)
            .await?;
    if member {
        return Err(EconomyError::Invalid);
    }
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM mafia.family_members WHERE family_id=$1")
        .bind(family)
        .fetch_one(&mut *tx)
        .await?;
    if n >= cfg.family_capacity {
        return Err(EconomyError::Invalid);
    }
    sqlx::query("INSERT INTO mafia.family_members(owner,family_id) VALUES ($1,$2)")
        .bind(owner)
        .bind(family)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(())
}
pub async fn family_leave_in(
    tx: &mut Transaction<'_, Postgres>,
    owner: i64,
) -> Result<(), EconomyError> {
    economy::lock_owners_allow_inactive(tx, [owner]).await?;
    let family: Option<i64> =
        sqlx::query_scalar("SELECT family_id FROM mafia.family_members WHERE owner=$1")
            .bind(owner)
            .fetch_optional(&mut **tx)
            .await?;
    let Some(family) = family else { return Ok(()) };
    sqlx::query("SELECT id FROM mafia.families WHERE id=$1 FOR UPDATE")
        .bind(family)
        .fetch_one(&mut **tx)
        .await?;
    sqlx::query("DELETE FROM mafia.family_members WHERE owner=$1")
        .bind(owner)
        .execute(&mut **tx)
        .await?;
    let successor:Option<i64>=sqlx::query_scalar("SELECT owner FROM mafia.family_members WHERE family_id=$1 ORDER BY joined_at,owner LIMIT 1").bind(family).fetch_optional(&mut **tx).await?;
    if let Some(next) = successor {
        sqlx::query(
            "UPDATE mafia.families SET owner=CASE WHEN owner=$2 THEN $3 ELSE owner END WHERE id=$1",
        )
        .bind(family)
        .bind(owner)
        .bind(next)
        .execute(&mut **tx)
        .await?;
    } else {
        sqlx::query("UPDATE mafia.families SET active=false WHERE id=$1")
            .bind(family)
            .execute(&mut **tx)
            .await?;
    }
    Ok(())
}
pub async fn family_leave(pool: &PgPool, owner: i64) -> Result<(), EconomyError> {
    let mut tx = pool.begin().await?;
    family_leave_in(&mut tx, owner).await?;
    tx.commit().await?;
    Ok(())
}

/// Pays the last closed week, exactly once per rank and recipient. Callers may
/// retry after a crash. The window is computed in Asia/Tashkent, not host time.
pub async fn pay_week(pool: &PgPool, week_start: i64) -> Result<(), EconomyError> {
    let end = week_start
        .checked_add(604800)
        .ok_or(EconomyError::Invalid)?;
    // Monday 00:00 in Asia/Tashkent. Arbitrary overlapping windows must never
    // produce a second payout for the same results.
    if week_start < 0 || end > unix_now() || (week_start + 277200).rem_euclid(604800) != 0 {
        return Err(EconomyError::Invalid);
    }
    let mut tx = pool.begin().await?;
    sqlx::query("SELECT pg_advisory_xact_lock(716394207)")
        .execute(&mut *tx)
        .await?;
    let rows=sqlx::query("SELECT owner,count(*) FILTER(WHERE won) AS wins,count(*) AS played,min(finished_at) FILTER(WHERE won) AS first_win FROM mafia.game_results WHERE counted AND finished_at>=$1 AND finished_at<$2 GROUP BY owner HAVING count(*) FILTER(WHERE won)>0 ORDER BY wins DESC,played,first_win,owner LIMIT 10").bind(week_start).bind(week_start+604800).fetch_all(&mut *tx).await?;
    let ids = rows
        .iter()
        .map(|r| r.try_get::<i64, _>("owner"))
        .collect::<Result<Vec<_>, _>>()?;
    economy::lock_owners_allow_inactive(&mut tx, ids).await?;
    let config = settings::social(&mut tx).await?;
    if !config.league_enabled {
        return Ok(());
    }
    for (i, row) in rows.into_iter().enumerate() {
        let owner: i64 = row.try_get("owner")?;
        let amount = config.weekly_rewards[i];
        let exists: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM mafia.weekly_payouts WHERE week_start=$1 AND rank=$2)",
        )
        .bind(week_start)
        .bind(i as i32 + 1)
        .fetch_one(&mut *tx)
        .await?;
        if exists {
            continue;
        }
        sqlx::query(
            "INSERT INTO mafia.weekly_payouts(week_start,owner,rank,amount) VALUES ($1,$2,$3,$4)",
        )
        .bind(week_start)
        .bind(owner)
        .bind(i as i32 + 1)
        .bind(amount)
        .execute(&mut *tx)
        .await?;
        if amount > 0 {
            let op = format!("weekly:{week_start}:{owner}");
            sqlx::query("INSERT INTO mafia.operations(id,owner,request_key,kind,payload,result) VALUES ($1,$2,$1,'weekly_reward',$3,'{}')").bind(&op).bind(owner).bind(json!({"week":week_start,"rank":i+1})).execute(&mut *tx).await?;
            economy::post(
                &mut tx,
                &op,
                Currency::Sc,
                vec![(Some(owner), amount), (None, -amount)],
            )
            .await?;
        }
    }
    tx.commit().await?;
    Ok(())
}
pub async fn tick(pool: &PgPool) -> Result<(), EconomyError> {
    // Recover closed weeks after downtime, rather than forgetting rewards if
    // the server was stopped for more than one Monday. Bound each batch.
    let weeks:Vec<i64>=sqlx::query_scalar("SELECT DISTINCT extract(epoch FROM (date_trunc('week',to_timestamp(r.finished_at) AT TIME ZONE 'Asia/Tashkent') AT TIME ZONE 'Asia/Tashkent'))::bigint AS week FROM mafia.game_results r WHERE r.counted AND r.won AND r.finished_at<extract(epoch FROM (date_trunc('week',now() AT TIME ZONE 'Asia/Tashkent') AT TIME ZONE 'Asia/Tashkent'))::bigint AND NOT EXISTS(SELECT 1 FROM mafia.weekly_payouts p WHERE p.week_start=extract(epoch FROM (date_trunc('week',to_timestamp(r.finished_at) AT TIME ZONE 'Asia/Tashkent') AT TIME ZONE 'Asia/Tashkent'))::bigint) ORDER BY week LIMIT 12").fetch_all(pool).await?;
    for week in weeks {
        pay_week(pool, week).await?;
    }
    Ok(())
}
