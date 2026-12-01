# phoenix-members-ui

Member list building blocks: elapsed and "since" labels, server tag chip, group header, row placeholder, bot tag and verified check, mobile status avatar, and the activity sub-text under a member or DM name (with the activity counter rules).

## Contents

- `host.rs`: `MembersHost: AppHost`, the app hooks of the list (member lookups, role style, typing, voice, activity feed, decorations, tag chip, names, profile and menu actions).
- `local.rs`: rows of the locally built member list (hoisted role buckets, online, offline) and the new member check, with their tests.
- `parts.rs`: stateless views and the `SubText` model, with their unit tests.
- `view.rs`: member list rows generic over `MembersHost`: activity section, group headers, member rows, thread member rows, empty thread view, DM and self sub-text.

## Dependencies

- Uses: `phoenix-backend`, `phoenix-host`, `phoenix-i18n`, `phoenix-media`, `phoenix-model`, `phoenix-shell-ui`, `phoenix-text`, `phoenix-theme`, `phoenix-ui-kit`.
- Used by: `phoenix-app` (`ui/members/host.rs` implements `MembersHost` for `PhoenixApp`, `ui/members.rs` re-exports `parts` and `view`).

## Testing

`cargo test -p phoenix-members-ui`. The layout test of the custom status row stays in `phoenix-app` because it renders the app's status label.

## Owner zone

Members. Architecture overview: [docs/ARCHITECTURE.md](../../docs/ARCHITECTURE.md).
