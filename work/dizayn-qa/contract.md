# KartaXona prototype contract

Actual usable product UI, not marketing. Established product requirements come from outputs/KartaXona-TZ.md, Elvista and Durak phone observations. Display home with clear primary action, game selection and reward progress. New user has an optional short contextual tutorial. Returning user can play or create a room. Invite does not lose its destination on language choice.

Visual direction is a premium contemporary card room. Warm paper text on ink, restrained champagne gold, emerald felt, original SVG playing cards, subtle translucent surfaces on menus. No photographic wallpaper behind gameplay. Rendered cards are the subject. All assets are local. Desktop uses a sidebar and secondary activity column. Mobile prioritizes the main action and thumb controls with bottom navigation.

Target viewports are 390x844, 360x640 and 1440x1000. Check no horizontal overflow, long localized labels, touch targets, keyboard focus, reduced motion. Header, navigation and modal must not overlap. Dialogs contain focus and restore it on close. Three languages cover all essential actions.

States to exercise
- loading via matchmaking, cancel or continue with practice
- empty via private lobby with empty seats and invitation
- error via disconnected table and retry
- partial via lobby with one of four seats occupied
- success via tutorial completion and reward confirmation
- permission via invite sharing denied or unsupported, with selectable link fallback

This is a local frontend design prototype. All people, balances and competition data are explicitly demo data. No payment, channel membership, network match or Telegram identity is live. Tutorial interaction illustrates rules, not a complete rules engine.
