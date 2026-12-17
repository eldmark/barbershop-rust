# Client portal

Public pages in Spanish with their own layout (`resources/views/layouts/portal.html`, no sidebar). Look: `DESIGN.md`, "Portal del cliente"; styles in `resources/sass/_portal.scss`, scoped under `.portal`.

| URL | Who | What |
|---|---|---|
| `/` | everyone | Statement, one "Reservar" call to action, services board |
| `/login`, `/register` | guests | The `@csgt/sidebar` auth screens inside the portal layout (`AUTH_LAYOUT=layouts.portal`) |
| `/inicio` | logged in | `AUTH_HOME`: clients go to `/mis-reservas`, staff to `/home` |
| `/reservar` | clients | Booking in three steps on one page (`portal-booking`); `?servicio=ID` preselects a service |
| `/reservar/horarios?service=&date=[&reschedule=]` | clients | JSON slot grid |
| `/mis-reservas` | clients | Own reservations (`portal-reservations`) |
| `/mis-reservas/{id}/cancelar`, `/mis-reservas/{id}/reprogramar` | clients | Cancel, move; JSON |

Registration gives the client role (`roles::give_client_role`, called by the `csgt_auth::Registered` listener in `src/listeners/mod.rs` inside the register transaction). Permissions are the `portal.reservations.*` ones of `src/roles.rs`.

## Opening hours

Environment variables (defaults in `.env.example`), read by `config::shop::Shop` and validated by `services::availability::Hours`; invalid values are logged and the defaults used.

| Variable | Default | Meaning |
|---|---|---|
| `SHOP_OPEN`, `SHOP_CLOSE` | `09:00`, `19:00` | First start; a service must end by closing time |
| `SHOP_DAYS` | `1,2,3,4,5,6` | Open ISO weekdays (1 Monday, 7 Sunday) |
| `SHOP_SLOT_MINUTES` | `30` | Distance between offered starts |
| `SHOP_DAYS_AHEAD` | `30` | Booking window, counting today |
| `SHOP_TIMEZONE` | `America/Guatemala` | Decides "today" and "now" |

## How slots are computed

On the server (`availability::grid`). For a service and a day: the day must be open and inside the window; the barbers are active users with the `employee` role; each barber's busy ranges are their pending and completed reservations that day (start to start plus the service's duration; cancelled and deleted ones are free); a start is offered when it is on the grid, not before now (today), ends by closing and shares no minute with a busy range (back to back is fine). Booking and rescheduling re-check the day, grid and past rules and then call `reservations::book` / `reschedule`, whose row lock makes concurrent bookings take turns (conflict answers 409). The grid when rescheduling ignores the reservation being moved.

## Ownership

Every lookup by id is scoped to the logged-in client (`handlers::portal::own`): another client's reservation, or a deleted one, is a 404 on cancel, reschedule and the reschedule grid. The client of a booking is always the session user.
