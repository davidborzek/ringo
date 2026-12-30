# Rhai frontend (removed in 0.15.0)

ringo-flow 0.15.0 removed the Rhai scripting frontend. Scenarios are written in
JavaScript or TypeScript only — see [Writing scenarios](writing-scenarios.md).

## What changed

- `.rhai` scenarios no longer run. `ringo-flow run x.rhai`, `ringo-flow check x.rhai`
  and a `serve` monitor pointing at a `.rhai` file fail with a pointer to this page.
- A directory holding only `.rhai` files fails the same way. In a directory that
  mixes `.rhai` and `.js` files, the `.js` files run and the `.rhai` files are
  skipped with a warning on stderr.
- `ringo-flow docs` and the `.d.rhai` definitions are gone. `ringo-flow definitions`
  now writes the TypeScript `ringo-flow.d.ts`; `--lang js` is still accepted.

Rhai had no usable IDE tooling, scoping rules that made shared fixtures awkward
(a `fn` cannot see top-level variables, and there is no `async`/`await`) and a
syntax few people know. The JavaScript frontend ships a generated
[`ringo-flow.d.ts`](ringo-flow.d.ts), so any editor with TypeScript support
type-checks the whole DSL while you type.

## Migrating a scenario

The vocabulary maps almost one-to-one; the differences are naming
(`snake_case` → `camelCase`), object literals, and `await` on the blocking verbs.

| Rhai | JavaScript |
|------|------------|
| `agent("A", #{ … })` | `new Agent("A", { … })` |
| `#{ key: value }` | `{ key: value }` |
| `\|\| assert(x).equals(y)` | `() => expect(x).toBe(y)` |
| `await_until(cond, "10s")` | `await until(cond, "10s")` |
| `default_timeout("10s")` | `defaultTimeout("10s")` |
| `State::Ringing` | `State.Ringing` |
| `assert(x).is_true()` | `expect(x).toBeTruthy()` |
| `assert(x).is_present()` | `expect(x).toBeDefined()` |
| `assert(x).at_least(n)` | `expect(x).toBeGreaterThanOrEqual(n)` |
| `assert(x).at_most(n)` | `expect(x).toBeLessThanOrEqual(n)` |
| `assert(x).contains(s)` | `expect(x).toContain(s)` |
| `a.send_audio(silent())` | `a.sendAudio(silence())` |
| `a.verify_audio(440, "5s")` | `await a.verifyAudio(440, "5s")` |
| `verify_audio_connection(a, b)` | `await verifyAudioConnection(a, b)` |
| `agent.quality.packet_loss` | `agent.quality?.packetLoss` |
| `mock_server()` | `new MockServer()` |
| `hooks.on(m, p, \|req\| …)` | `hooks.respond(m, p, (req) => …)` |
| `hooks.request_count(p)` | `hooks.requestCount(p)` |
| `hooks.last_request(p)` | `hooks.lastRequest(p)` |
| `req.json("event")` | `JSON.parse(req.body).event` |
| `parallel([\|\| …, \|\| …])` | `await Promise.all([…])` |
| `load_env("ci.env")` | `loadEnv("ci.env")` |

Two structural differences beyond the names:

- **`await` the blocking verbs.** `until`, `wait`, `http`, `verifyAudio` and
  `verifyAudioConnection` return Promises. Instant verbs (`dial`, `accept`,
  `hangup`, `dtmf`, …) stay synchronous. A scenario body that awaits anything
  must be `async`.
- **Fixtures live in closure variables.** Rhai forced shared state through the
  `setup()` context because functions could not see the top level. In JS you can
  still use the `ctx` argument, but declaring `let caller;` up top and assigning
  it in `setup()` is both shorter and fully typed — see
  [Writing scenarios](writing-scenarios.md).

The full API is in the [JS API reference](js-api/index.md).
