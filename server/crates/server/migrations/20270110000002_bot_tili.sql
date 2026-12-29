-- Bot hammaga o'zbekcha yozadi (egasining qarori), boshqa tilda faqat uni ilovada o'zi tanlagan odamga.
-- Shu paytgacha `lang` Telegram ilovasining tili edi, tanlov emas: tozalanadi. Aksiya xabarini boshqa
-- tilda olganlar navbatga qaytadi va o'zbekchasini oladi.
update promo_letters l set sent_at = null, delivered = false
  from players p where p.id = l.player_id and l.delivered and p.lang is not null and p.lang not like 'uz%';
update players set lang = null where lang is not null;
update tournaments t
   set data = jsonb_set(t.data, '{players}',
       (select coalesce(jsonb_agg(p.v - 'lang' order by p.n), '[]') from jsonb_array_elements(t.data -> 'players') with ordinality p(v, n)))
 where t.status = 'registering' and jsonb_typeof(t.data -> 'players') = 'array';
