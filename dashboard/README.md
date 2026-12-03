# Crusade-net web control plane

Desktop-first browser application and the only planned user-facing application. It controls and observes backend execution; it does not provide distributed compute from the browser.

- `app/` — routes and application shell.
- `components/` — shared interface components.
- `features/experiments/` — experiment creation and history.
- `features/topology/` — resource and network visualization.
- `features/telemetry/` — live status and benchmark views.
- `lib/` — API client, types and utilities.
- `public/` — static assets.

Dashboard implementation follows the simulator and runtime contracts; no dashboard application is implemented yet.
