-- Guruhda ko'ringan odamlar: `/chaqir` ularni belgilab chaqiradi (Telegram botga a'zolar ro'yxatini bermaydi).
-- Faqat yangi jadval: eski server nusxasi ham shu baza bilan ishlayveradi.
create table group_members (
    chat_id bigint not null,
    user_id bigint not null,                      -- o'yinni ochmagan bo'lishi mumkin: players ga bog'lanmaydi
    name    text not null,
    primary key (chat_id, user_id)
);
