import test from 'node:test';
import assert from 'node:assert/strict';
import { ensureBrazilOnly } from './cloudflare.mjs';

function mockCloudflare(existing = []) {
  const rules = [...existing];
  async function request(path, body) {
    if (path.startsWith('zones?')) return [{ name: 'aidamsrib.com', status: 'active', id: 'zone', account: { id: 'account' } }];
    if (path.endsWith('/entrypoint')) return { rules };
    if (body?.rules) rules.push(...body.rules);
    else if (body) {
      assert.equal(body.position.index, 1);
      rules.unshift(body);
    }
    return rules.length ? [{ id: 'set', kind: 'zone', phase: 'http_request_firewall_custom' }] : [];
  }
  return { request, rules };
}

test('installs once and preserves existing rules', async () => {
  for (const old of [[], [{ action: 'skip' }]]) {
    const { request, rules } = mockCloudflare(old);
    await ensureBrazilOnly(request, true);
    await ensureBrazilOnly(request, true);
    assert.equal(await ensureBrazilOnly(request), 'account');
    assert.deepEqual(rules.slice(1), old);
    assert.equal(rules[0].expression, '(http.host in {"aidamsrib.com" "www.aidamsrib.com"} and ip.src.country ne "BR")');
    assert.equal(rules[0].action, 'block');
  }
});

test('rejects missing, disabled, altered or lower priority blocks', async () => {
  const { request, rules } = mockCloudflare();
  await assert.rejects(ensureBrazilOnly(request));
  await ensureBrazilOnly(request, true);
  const [rule] = rules;
  for (const change of [{ enabled: false }, { action: 'log' }, { expression: 'false' }]) {
    await assert.rejects(ensureBrazilOnly(mockCloudflare([{ ...rule, ...change }]).request));
  }
  rules.unshift({ action: 'skip' });
  await assert.rejects(ensureBrazilOnly(request));
});
