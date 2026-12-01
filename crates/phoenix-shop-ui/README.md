# phoenix-shop-ui

The collectibles shop and the quest helpers of Discord Phoenix.

## What it holds

- `model.rs`, `catalog.rs`, `collection.rs`, `buy.rs`, `pdp.rs`, `look.rs`: shop data, parsing of the storefront and pricing payloads, layout numbers taken from the client CSS.
- `page.rs`: the shop page itself (header tabs, game shop menu, cards, carousels, hero, marketing tiles, picks feed, search), generic over `H: ShopHost`.
- `host.rs`: `ShopHost: AppHost`, the few things the page needs from the app (product and purchase modals, the guarded wishlist write, the catalog and collection views still in phoenix-app, sidebar width, localized placeholders).
- `quest.rs`: quest video sizing.
- `quests.rs`: the Quests page (parsing, sort and filters, tiles, sponsored hero, claimed tab, popouts, home hero seen store), generic over `H: QuestHost`.
- `quest_bar.rs`: the quest progress bar above the user panel and its expanded card.
- `quest_modals.rs`: the quest video modal and the disclosure modal.
- `QuestHost: ShopHost` in `host.rs`: guarded quest writes, quest menus, the orbs shop route, the verified badge and the viewport height.

## Dependencies

`phoenix-api`, `phoenix-backend`, `phoenix-base`, `phoenix-host`, `phoenix-i18n`, `phoenix-media`, `phoenix-modals-ui`, `phoenix-model`, `phoenix-text`, `phoenix-theme`, `phoenix-ui-kit`, gpui and gpui-component.

## Used by

`phoenix-app`, which implements `ShopHost` for `PhoenixApp` in `ui/shop_page.rs` and `QuestHost` in `ui/quests_page.rs`, and reexports the modules.

## Tests

`cargo test -p phoenix-shop-ui`
