# phoenix-members-ui

Member list building blocks: elapsed and "since" labels, server tag chip, group header, row placeholder, bot tag and verified check, mobile status avatar, and the activity sub-text under a member or DM name (with the activity counter rules).

## Contents

- `host.rs`: `MembersHost`, the two app hooks the sub-text needs (status label with markup, emoji tooltip text).
- `parts.rs`: stateless views and the `SubText` model, with their unit tests.

## Dependencies

- Uses: `phoenix-backend`, `phoenix-i18n`, `phoenix-media`, `phoenix-model`, `phoenix-theme`, `phoenix-ui-kit`.
- Used by: `phoenix-app` (`ui/members.rs` implements `MembersHost` for `PhoenixApp` and re-exports `parts`).

## Testing

`cargo test -p phoenix-members-ui`. The layout test of the custom status row stays in `phoenix-app` because it renders the app's status label.

## Owner zone

Members. Architecture overview: [docs/ARCHITECTURE.md](../../docs/ARCHITECTURE.md).
