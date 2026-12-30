// The two-party showcase authored in TypeScript: `ringo-flow run` strips the
// erasable type syntax and runs the file as JavaScript directly — no transpile
// step (see Writing scenarios in the docs). The interface and annotations are
// for `tsc --noEmit` and editor completion only; they never reach the runtime.
//
// Run with:
//   ringo-flow run crates/ringo-flow/examples/two-party.ts

/** The SIP credentials for one leg, straight from the environment. */
interface Leg {
  user: string;
  pass: string;
}

const leg = (name: string, creds: Leg): Agent =>
  new Agent(name, {
    username: creds.user,
    domain: env("SIP_DOMAIN"),
    password: creds.pass,
  });

scenario("answered call", async () => {
  const caller = leg("caller", { user: env("A_USER"), pass: env("A_PASS") });
  const callee = leg("callee", { user: env("B_USER"), pass: env("B_PASS") });

  caller.register();
  await until(() => expect(caller.registered).toBeTruthy(), "10s");

  caller.dial(callee);
  await until(() => expect(callee.state).toBe(State.Ringing), "15s");
  callee.accept();
  await until(() => expect(caller.state).toBe(State.Established), "10s");

  expect(caller.quality?.mos).toBeGreaterThanOrEqual(4.0);

  caller.sendAudio(tone(440));
  callee.sendAudio(tone(480));
  await Promise.all([callee.verifyAudio(440, "5s"), caller.verifyAudio(480, "5s")]);

  caller.hangup();
});
