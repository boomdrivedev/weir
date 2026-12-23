// Makes drives on the cloud's local stage and prints their ids alone, one
// on each line. The `cloud.sh` of weir-attach and of weir-resident each run
// it once the stage answers, and each of their tests takes one drive:
//
//   node packages/make-drives/src/main.ts <checkout of the cloud> <origin> <count>
//
// A member signs each drive's make with a passkey. The cloud's own signer
// for its tests, `aStartSigner` of
// workers/control-plane/test/ledger/signed-start.ts, registers one for the
// stage's member and signs with it. This file imports it from the checkout,
// whose dependencies are installed, so it holds no key and none of the
// cloud's code. The stage takes a member's first passkey once, so the
// stage must keep nothing of an earlier run.

import { registerHooks } from "node:module";
import { join } from "node:path";
import { pathToFileURL } from "node:url";

/** What the cloud's signer calls the stage through. */
interface Stage {
  readonly origin: string;
  readonly get: (path: string) => Promise<Response>;
  readonly post: (path: string, body: unknown) => Promise<Response>;
}

/** The part of the cloud's module that this file reads. */
interface SignedStart {
  readonly aStartSigner: (
    stage: Stage,
  ) => (account: string, name: string) => Promise<{ readonly body: unknown }>;
}

const [tree, origin, count] = process.argv.slice(2);
if (tree === undefined || origin === undefined || count === undefined) {
  console.error("usage: node main.ts <checkout of the cloud> <origin> <count>");
  process.exit(2);
}

// The cloud's modules import each other with no extension, which its
// bundler resolves and Node does not.
registerHooks({
  resolve(specifier, context, next) {
    try {
      return next(specifier, context);
    } catch (error) {
      if (!specifier.startsWith(".")) throw error;
      try {
        return next(`${specifier}.ts`, context);
      } catch {
        return next(`${specifier}/index.ts`, context);
      }
    }
  },
});
const module = join(tree, "workers/control-plane/test/ledger/signed-start.ts");
const { aStartSigner } = (await import(pathToFileURL(module).href)) as SignedStart;

const stage: Stage = {
  origin,
  get: (path) => fetch(`${origin}${path}`, { headers: { origin } }),
  post: (path, body) =>
    fetch(`${origin}${path}`, {
      method: "POST",
      headers: { "content-type": "application/json", origin },
      body: JSON.stringify(body),
    }),
};

/** The body of `response`, which must have the status `status`. */
async function bodyOf(response: Response, status: number): Promise<unknown> {
  if (response.status !== status) {
    throw new Error(`${response.url} answered ${response.status}, not ${status}`);
  }
  return response.json();
}

const listed = (await bodyOf(await stage.get("/session/accounts"), 200)) as {
  accounts: { id: string }[];
};
const account = listed.accounts[0]?.id;
if (account === undefined) throw new Error("the stage's member has no account");
const signed = aStartSigner(stage);
for (let made = 1; made <= Number(count); made += 1) {
  const { body } = await signed(account, `atlas-${made}`);
  const answer = await stage.post(`/api/accounts/${account}/drives`, body);
  const { drive } = (await bodyOf(answer, 201)) as { drive: string };
  console.log(drive);
}
