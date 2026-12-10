const assert = require('node:assert/strict');
const fs = require('node:fs');
const Module = require('node:module');

let request;
let response;
function capture(payload) {
  assert.equal(request, undefined, 'unexpected second invocation');
  request = JSON.parse(payload);
  return JSON.stringify(response);
}

const core = {
  invoke: async (payload) => capture(payload),
  invoke_sync: capture,
  init_client: () => { throw new Error('fixture probe attempted authentication'); },
  init_client_oidc: () => { throw new Error('fixture probe attempted authentication'); },
  release_client: () => {},
};

const load = Module._load;
Module._load = function (name, ...args) {
  return name === '@1password/sdk-core' ? core : load.call(this, name, ...args);
};

const { SharedCore, InnerClient } = require('./node_modules/@1password/sdk/dist/core.js');
const { Items } = require('./node_modules/@1password/sdk/dist/items.js');
const { Vaults } = require('./node_modules/@1password/sdk/dist/vaults.js');
Module._load = load;

function hydrate(value) {
  if (Array.isArray(value)) return value.map(hydrate);
  if (value && typeof value === 'object') {
    if ('$bytes' in value) return Uint8Array.from(value.$bytes);
    if ('$date' in value) return new Date(value.$date);
    return Object.fromEntries(Object.entries(value).map(([key, entry]) => [key, hydrate(entry)]));
  }
  return value;
}

async function main() {
  const client = new InnerClient(1, new SharedCore(), {});
  const items = new Items(client);
  const vaults = new Vaults(client);
  const requests = [];
  for (const scenario of JSON.parse(fs.readFileSync('scenarios.json', 'utf8'))) {
    const isItem = scenario.method.startsWith('Items');
    const name = scenario.method.slice(isItem ? 'Items'.length : 'Vaults'.length);
    const method = name[0].toLowerCase() + name.slice(1);
    request = undefined;
    response = scenario.response;
    try {
      const service = isItem ? items : vaults;
      await service[method](...scenario.args.map(hydrate));
      assert.ok(request, 'no invocation captured');
      requests.push(request);
    } catch (error) {
      throw new Error(`${scenario.method}/${scenario.case}`, { cause: error });
    }
  }
  fs.writeFileSync('requests.json', JSON.stringify(requests));
}

main().catch((error) => {
  console.error(error);
  process.exitCode = 1;
});
