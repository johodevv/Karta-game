# Hub maketiga mos ishlab chiqarish rasmlari

2027-01-02. Built-in `image_gen`, CLI/API fallback ishlatilmadi. Uslub referensi: `hub-complete-v2.png`. Bu safar UI screenshot emas, ilovada alohida ishlatiladigan rasmlar yaratildi. Bura/Durak kartalari mavjud asl `assets/cards/` rasmlaridan HTML/CSS fan bilan chiziladi; yangi o‘yin kartasi yuzlari yasalmadi.

Umumiy prompt (barcha besh aktivga):

> Create ONE finished production game-menu thumbnail illustration, wide 16:9 aspect ratio, tightly framed luxury realistic 3D game art. Match the miniature art style in the reference menu board, NOT its UI layout. Rich warm highlights, dark premium palette, detailed tactile materials. No typography, no lettering, no logo, no border, no UI, no watermark. Image fills canvas edge to edge; subject readable at 180 pixels wide. This is an individual art asset, not a mockup or collage.

Har rasmning Subject qo‘shimchasi:

- `chess-v1.webp`: A beautifully carved golden ivory chess knight in the foreground on a warm walnut and ebony chessboard, two dark pieces softly out of focus behind, dramatic golden rim lighting. Knight faces left. Brown/black/gold palette.
- `checkers-v1.webp`: Three tactile wooden checkers pieces, two honey gold and one glossy charcoal black, on a warm wooden checkers board, close-up low viewpoint, softly defocused board receding, luxurious amber lighting. No chess pieces.
- `billiards-v1.webp`: A glossy black eight ball foreground, red ball behind left and yellow ball behind right, a wooden cue with blue chalk tip crossing lower right, on emerald green pool felt. Cinematic game icon look, no casino imagery.
- `mafia-v1.webp`: An anonymous noir mafia character silhouette wearing a black fedora and black tailored suit, a pale theatrical half-mask floating to the right, cinematic crimson red gradient backdrop, refined gold rim light, clean iconic composition. No weapon.
- `battle-v1.webp`: Wide panoramic game banner art only, 3:1 aspect ratio. Antique gold shield with a silhouetted Central Asian city skyline and two crossed ceremonial swords on LEFT THIRD. Smoky amber horizon with distant domes and minarets, fading to almost black on RIGHT TWO THIRDS for live HTML text. Luxurious gold bronze dark palette. No words, letters, labels, logos, frames or UI.

Tayyor rasmlar `work/kartaxona-ui-next/server/web/assets/hub/` ichida. PNG manbalari built-in generated_images joyida ham saqlandi. FFmpeg bilan geometrik o‘zgartirishsiz WebP formatiga kodlandi (quality84), jami643518bayt. Mavjud gameplay assetlari o‘zgarmadi. Matnlar va tugmalar rasm ustiga live HTML bilan qo‘yiladi, ichki rasmga chizilgan matn yoki screenshot UI ishlatilmaydi.
