-- Oltin a'zolik: har 5 ta o'ynagan do'st uchun 30 kun oltin ramka va kunlik sovg'a ×2.
-- Faqat yangi ustun: eski server nusxasi ham shu baza bilan ishlayveradi.
alter table players add column gold_until timestamptz;

-- Shartni oldin bajarganlarga bugundan 30 kun.
update players p set gold_until = now() + interval '30 days'
  from (select inviter from referrals where rewarded_at is not null group by inviter having count(*) >= 5) r
 where r.inviter = p.id;
