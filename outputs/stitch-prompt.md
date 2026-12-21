# Stitch AI uchun prompt: KartaXona dizayni

Bu fayl Google Stitch (stitch.withgoogle.com) uchun yozildi. Maqsad: Stitch'dan KartaXona Mini App'ning professional dizaynini olish va uni Claude qilgan dizayn bilan solishtirish.

## Qanday ishlatiladi

1. Stitch'da yangi loyiha oching. Rejimni **Mobile** qiling. Agar ekran yo'nalishini so'rasa, **landscape** (yotiq) tanlang.
2. Avval pastdagi **1. Umumiy uslub** promptini yuboring. Bu dizayn tizimini (ranglar, shrift, tugmalar) belgilaydi.
3. Keyin **2. Ekranlar** bo'limidagi promptlarni bittadan yuboring. Har biri bitta ekran. Stitch bir vaqtda bitta ekranni yaxshiroq chizadi.
4. Burkozel suratlarini **namuna** sifatida yuklang (Stitch'da rasm biriktirish tugmasi bor). Qaysi ekranga qaysi surat kerakligi har promptning tepasida yozilgan. Surat nomlari siz yuborgan `SKRINSHOTLAR.html` dagi nomlar bilan bir xil.
5. Natija yoqmasa, o'sha ekranga qisqa tuzatish yozing, masalan: "make the buttons bigger", "brighter colors", "less buttons".
6. Tayyor ekranlarni Figma'ga yoki rasm (PNG) qilib eksport qiling va menga yuboring. Men ularni kodga o'tkazaman.

Promptlar inglizcha. Stitch inglizcha matnni yaxshiroq tushunadi. Ekrandagi yozuvlar esa o'zbekcha bo'lib qoladi: ular promptda qo'shtirnoq ichida berilgan.

Muhim: Burkozel suratlari faqat **tartib va qulaylik (UX) namunasi**. Nomi, logosi, echki maskoti, rasmlari va karta chizmalari ko'chirilmaydi. Bu har promptda ham yozilgan.

---

## 1. Umumiy uslub (birinchi bo'lib yuboring)

```
Design a premium, modern mobile card game app called "KartaXona" for Telegram Mini Apps.
Games: "Bura" and "Durak" (classic Uzbek/Russian 36-card games). Audience: players in Uzbekistan, all ages.
All texts in Uzbek (Latin script), exactly as given in quotes.

Orientation: LANDSCAPE phone, 844×390 (also must work at 780×360). Every screen is designed for landscape.

Visual style:
- Bright, rich and joyful, NOT dark and dull. High contrast, saturated colors, easy on the eyes.
- Glassmorphism done properly: frosted glass panels (background blur 20–30 px, white tint 10–18%,
  1 px light border, soft inner highlight on top edge, large soft shadow), placed over a colorful,
  detailed background so the blur is clearly visible.
- Minimalism: few elements per screen, generous spacing, one clear primary action per screen,
  icons with short labels, no clutter, no tiny text (minimum 13 px, buttons 16–18 px).
- Background of menus: warm polished wood or a rich illustrated scene with depth (bokeh light,
  soft vignette), not flat brown.
- Accent palette: gold #FFC93C → amber #F59E0B (primary), emerald #22C55E (confirm/play),
  rose #F43F5E (take/leave/danger), turquoise #2DD4BF (info), violet #A78BFA (XP/level).
- Typography: headings in an elegant serif with gold gradient (like "Playfair Display"),
  UI text in a clean rounded sans (like "Nunito" or "Manrope"), bold weights for buttons.
- Buttons: large pill-shaped, glossy gradient, soft colored glow, pressed state shown.
  Primary = gold, positive = green, negative = rose, secondary = frosted glass.
- Round icon buttons 48 px, frosted glass with a gold icon; red dot for notifications.
- Coins: shiny gold coin icon with the amount, inside a glass pill with a green "+" button.
- Motion (show in annotations): cards fly from the deck when dealt, played cards slide to the
  table center, the winning cards glow gold, trick is swept to the winner, coins burst on win,
  buttons have bounce and glow on tap, panels fade and scale in.
- Playing cards: LARGE, bright white faces with crisp vivid suit colors (red #E11D48, black #111),
  rounded corners, subtle shadow. Never faded, never sepia. In the player's hand cards are
  about 30% of screen height.

Reference images show the UX layout of a popular card game (Burkozel). Use them ONLY for layout,
sizes and flow. Do NOT copy its name, logo, goat mascot, illustrations, card art or colors one to one.
Brand: "KartaXona" logo = bold 3D gold serif wordmark, the letter "O" replaced by a round shield
emblem with a stylized eight-pointed Uzbek girih star.
```

---

## 2. Ekranlar (bittadan yuboring)

### 2.1 Bosh sahifa
Namuna surat: `home.png`, `home2.png`

```
Screen: Home (landscape).
Center: big "KartaXona" logo. Below it two large stacked pill buttons:
primary gold "BOT BILAN O‘YNASH" (robot icon) and glass "ONLAYN" (two-people icon).
Top bar: left = player avatar (rounded square, initial letter) + name "Ali" + "Daraja 3" with a thin violet XP bar;
center = segmented switch "Bura | Durak"; right = coin pill "5 000" with green "+", and a gear icon (settings).
Bottom row, centered, 5 round glass icon buttons with small labels:
"Kunlik mukofot" (gift, red dot), "Do‘kon" (bag), "Turnirlar" (trophy), "Liga" (star medal), "Vazifalar" (checklist).
Background: bright warm wood table with a few playing cards scattered at the edges, soft light from the top.
Keep the center clean. Nothing overlaps the logo or buttons.
```

### 2.2 Onlayn zal
Namuna surat: `lobby.png`, `tables.png`

```
Screen: Online lobby (landscape).
Top bar: back button, title "Onlayn · Bura", coin pill on the right.
Left glass panel (40% width): tabs "Stollar | Turnirlar"; list of open tables, each row = host avatar,
host name, "2/4" seats icon, game rules chips ("Chegara 12"), and a big gold stake "500" with coin on the right;
selected row highlighted turquoise.
Right glass panel (35%): tabs "Reyting · Bura | Reyting · Durak"; my league card (bronze medal, "Bronza", rating "1000"),
then top-10 rows (place, medal, name, rating).
Bottom: refresh round button, key round button ("Kod bilan kirish"), and a wide green button "+ Stol ochish".
```

### 2.3 Stol ochish
Namuna surat: `create.png`, `createOpt.png`

```
Screen: Create table (landscape), as a large centered glass sheet.
Title "Stol ochish · Bura".
Stake slider with ticks "Tekin, 100, 500, 1K, 5K, 10K", gold coin knob.
Player count as 3 big selectable cards "2 kishi", "3 kishi", "4 kishi" (people icons), selected = gold.
Round options "Jarima chegarasi: 6 · 8 · 12" (circular chips).
Checkboxes: "Yopiq tashlash", "Faqat do‘stlar" with short hints.
Bottom: small previews "Stol" and "Karta orqasi" (tap to change), and a big green "Stol ochish" button.
```

### 2.4 Bura stoli, 2 kishi (eng muhim ekran)
Namuna surat: `game.png`, `playmove.png`, `playmove2.png`, `trick2.png`, `t5.png`

```
Screen: Bura game table, 2 players (landscape). This is the most important screen: make it beautiful and
very comfortable to play with one thumb.
Background: a rich, bright illustrated table (velvet felt with a large ornamental medallion in the center,
decorative flowers and gold stars at the edges, soft spotlight on the center).
Top center: opponent — square avatar, name "Malika", small glass chips "🂠 4" and "Jarima 3/12";
opponent's 4 face-down cards fanned, half hidden behind the top edge.
Top left: round glass menu button. Top right: deck with count "24 · Dasta" and the trump card turned sideways
under it, plus a round badge with the trump suit "♥".
Center: the played cards. The lead is 2 cards side by side. The opponent's answer that BEATS them lies ON TOP,
shifted slightly down-right and rotated 4°; an answer that does NOT beat goes UNDER the lead, shifted up-left,
partly hidden (face down if closed). The current winning cards have a gold glow.
A small status pill above: "Sizning navbatingiz · 25" with a circular timer.
Bottom center: my hand of 4 LARGE bright cards (~30% of screen height, lower part slightly off screen).
Selected cards are raised and outlined in gold.
Bottom left: my avatar with a timer ring, "Ochko 31", "Jarima 0/12".
Bottom right: ONE contextual button that appears only when the selection is valid:
green "Kesish" (beats) or glass "Yopish" (discard under) or gold "Yurish". No other buttons.
Small chat bubble button near my avatar.
Show the interaction in annotations: tap a card → all cards of the same suit get selected (lead);
tap a selected card → it is deselected; play by dragging the cards to the center or by the contextual button.
```

### 2.5 Bura stoli, 4 kishi
Namuna surat: `fourGame.png`, `fourPlay.png`, `threeGame.png`

```
Screen: Bura table, 4 players (landscape). Same style as the 2-player table.
Opponents: left, top and right. Side opponents show their face-down cards as a vertical fan at the screen edge,
avatar and name inside. Center shows four answers stacked over/under the lead as described before.
Keep my hand big at the bottom and one contextual action button at the bottom right.
```

### 2.6 Durak stoli
Namuna surat: `dattack.png`, `ddef.png`, `dtake.png`, `ddone.png`, `dturn.png`

```
Screen: Durak game table, 3 players (landscape), same table style.
Deck on the left edge with the trump card under it, sideways.
Center: attack/defense pairs — each attack card with the beating card on top, rotated 10°.
Opponents: left and right with role chips "hujumda" (gold) and "himoyada" (rose).
My hand: 6 large cards at the bottom; cards that cannot be played are slightly dimmed.
Bottom right: one big action button that changes by role: rose "Olaman", green "Bito", green "Tamom".
Annotate: tap a card to beat the only possible target; if there are several, the possible targets pulse gold.
```

### 2.7 Natija oynasi
Namuna surat: `result.png`, `result2.png`, `coinsEnd.png`

```
Screen: Game result overlay (landscape). Dimmed blurred table behind.
Big title "G‘alaba!" with gold glow and confetti (or "Bu safar omad kelmadi" for a loss, softer colors).
Standings list: place, avatar, name, points, penalties. My row highlighted.
Reward row: "+950" coins with a coin burst, "+40 XP" with a violet level bar ("Daraja 3 → 4").
Buttons: green "Yana o‘ynash", glass "Bosh menyu".
```

### 2.8 Kunlik mukofot (30 kunlik kalendar)
Namuna surat: `daily2.png`, `daily3.png`, `dailyHelp.png`

```
Screen: Daily reward calendar (landscape), centered glass sheet.
Title "Kunlik mukofot", chip "12/30-kun".
Grid of 30 day tiles (10 × 3): each shows "N-kun", coin icon and amount; days 7, 14, 21 are bigger chests,
day 30 is a special card-back reward with a glow. Claimed days are dimmed with a green check, today pulses green.
Big green button "Olish +1 050". Small note: "Kun o‘tkazib yuborsangiz hisob to‘xtab turadi."
```

### 2.9 Do'kon
Namuna surat: `skins.png`, `decks.png`, `tables.png`, `collection.png`

```
Screen: Shop (landscape).
Top bar: back, title "Do‘kon", coin pill.
Profile strip: avatar, name, "Daraja 3" with violet XP bar "240 / 300 XP".
Left vertical tabs: "Stollar", "Karta orqasi".
Grid of large item cards (4 per row): big preview (table art or card back art), name, star rarity,
price button with coin ("5 000") or green "Tanlash", the equipped one marked "Tanlangan" with a green check.
Items are colorful illustrated art, not plain colors.
```

### 2.10 Vazifalar, Liga, Turnirlar
Namuna surat: `tasks.png`, `tasks2.png`, `week.png`, `t3.png`, `t4.png`

```
Screen A: Tasks "Vazifalar" — glass sheet with rows: progress "0/1", task text
("Kanalga obuna bo‘ling", "1 ta onlayn o‘yinda yuting"), reward coin chip, button "O‘tish" / "Olish".
Screen B: League "Liga" — tabs "Bura | Durak"; my league card (medal, rating, progress to next league);
leaderboard; row of league medals "Bronza, Kumush, Oltin, Platina, Olmos, Chempion" with seasonal rewards.
Screen C: Tournaments "Turnirlar" — list of tournaments (trophy, name, "8/16 o‘yinchi", fee with coin, status chip),
and a tournament detail with a bracket (rounds left to right, winners highlighted gold), big button "Qatnashish".
```

### 2.11 Sozlamalar va chat

```
Screen A: Settings sheet "Sozlamalar": language segmented "UZ | RU | EN", toggle "Ovoz",
buttons "Qoidalar" and "Kod bilan kirish".
Screen B: In-game chat panel sliding from the right over the table: 8 quick phrases as chips
("Omad!", "Zo‘r yurish!", "Rahmat!", "Yaxshi o‘yin"...), a row of emoji, input "Xabar…" and gold "Yuborish".
Opponent's message appears as a white speech bubble next to their avatar.
```

---

## 3. Stol fonlari va karta orqalari uchun rasm promptlari

Stitch interfeysni chizadi, lekin stol va karta orqasi uchun **sifatli rasm** kerak (Burkozeldagidek chizilgan). Bularni rasm yaratadigan AI'da qiling: Gemini (Imagen), ChatGPT (rasm), Midjourney, Ideogram yoki Leonardo. Tayyor rasmlarni menga yuboring, men o'yinga qo'shaman.

O'lchamlar:
- Stol foni: 2400×1100 px (yotiq), markazi bo'sh va yorug'.
- Karta orqasi: 480×700 px, chetlarida 12 px hoshiya.

### Stol fonlari (har biri alohida)

```
Top-down view of a luxurious card game table for a mobile game, landscape 2400×1100.
Center: a large round ornamental medallion (light cream leather with gold Uzbek girih star pattern),
empty and evenly lit so playing cards stay readable. Around it: rich turquoise velvet felt
with soft texture, decorative painted pomegranate flowers and small gold stars near the edges only.
Bright, saturated, warm lighting, gentle vignette, painterly digital illustration, high detail, no text, no cards.
```

Rang va mavzu almashtirib yana 7 tasini oling:
1. "emerald green velvet, golden apricot blossoms"
2. "ruby red velvet, gold suzani embroidery border"
3. "deep night-blue velvet with constellations and a crescent moon"
4. "warm walnut wood with mother-of-pearl inlay"
5. "Samarkand blue tiles mosaic around the medallion (Registan style)"
6. "violet silk ikat (atlas) pattern"
7. "sunset desert caravan scene softly painted at the edges"

### Karta orqalari (har biri alohida)

```
Playing card back design, portrait 480×700, symmetric (looks the same upside down),
thin gold frame with rounded corners, rich illustrated center motif: [MAVZU],
bright jewel colors, high detail, elegant, modern premium mobile game style, no text, no numbers.
```

Mavzular: "Uzbek girih star mosaic in turquoise and gold", "blue Rishtan ceramic plate pattern",
"ikat silk (atlas) zigzag in magenta and gold", "suzani embroidery flowers on cream",
"golden pomegranates on deep red", "Samarkand dome and stars at night",
"stained glass peacock", "snow leopard in Tian Shan mountains".

---

## 4. Solishtirish

Stitch natijasi va Claude dizayni tayyor bo'lgach, ikkalasini bir xil ekranlar bo'yicha solishtiramiz:
bosh sahifa, onlayn zal, Bura stoli (2 va 4 kishi), Durak stoli, natija, kalendar, do'kon.
Qaysi biri yoqsa, o'shani asos qilamiz. Ikkalasidan ham yaxshi joylarini olish mumkin.
