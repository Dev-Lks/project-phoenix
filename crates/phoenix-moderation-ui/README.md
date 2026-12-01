# phoenix-moderation-ui

Moderation views: the join flow (onboarding, rules, lurking), member applications, the NSFW gate and verification banners, and the mod view side panel.

## Contents

- `join.rs`: onboarding and member verification models and parsers.
- `flow.rs`: the join flow screens (onboarding cover, prompts, dropdown, connections, rules) and the lurker, NSFW and verification gates, generic over `JoinHost: ModalsHost`. The app implements the trait (nav requests, linked accounts, discovery, NSFW channel state).
- `application.rs`: member application data.
- `application_view.rs`: the member application modal (rules, text and paragraph answers, choices, guild card, submit), generic over `H: ApplicationHost` (a `ModalsHost` extension declared in that file, implemented in `phoenix-app/src/ui/member_application.rs`).
- `gates.rs`: NSFW age gate, lurker banner and verification banner components.
- `mod_view.rs`: mod view constants, member and role parsing, permission math.
- `view.rs`: the mod view itself (state, header card, info, permissions, audit log and message history panels with their slide), generic over `ModViewHost: ModalsHost`. The app implements the trait and keeps the admin API loading.

## Dependencies

- Uses: `phoenix-backend`, `phoenix-base`, `phoenix-i18n`, `phoenix-media`, `phoenix-modals-ui`, `phoenix-model`, `phoenix-search-ui`, `phoenix-settings-ui`, `phoenix-theme`, `phoenix-ui-kit`.
- Used by: `phoenix-app`.

## Testing

Unit tests sit next to the code: `cargo test -p phoenix-moderation-ui`.

## Owner zone

Moderation. Architecture overview: [docs/ARCHITECTURE.md](../../docs/ARCHITECTURE.md).
