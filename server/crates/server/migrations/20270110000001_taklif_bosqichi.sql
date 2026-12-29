-- Do'st taklifi: birinchi o'yindan keyingi qism qachon berilgan va «do'stingiz hali o'ynamadi» eslatmasi qachon ketgan.
-- Faqat yangi ustunlar: eski server nusxasi ham shu baza bilan ishlayveradi.
alter table referrals add column first_at timestamptz;
alter table referrals add column nudged_at timestamptz;

-- Do'st chaqirish aksiyasi haqida bir martalik xabar: shu paytdagi hamma o'yinchi navbatga olinadi, keyin
-- qo'shilganlar emas. Server har bir odamga ko'pi bilan bir marta yuboradi (qayta yonsa ham).
create table promo_letters (
    player_id bigint primary key references players (id),
    sent_at   timestamptz,
    delivered boolean not null default false
);
insert into promo_letters (player_id) select id from players where id > 0;
