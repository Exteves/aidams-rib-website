import test from 'node:test';
import assert from 'node:assert/strict';
import { ensureCountryBlock } from './cloudflare.mjs';

function mockCloudflare(existing = []) {
  const rules = [...existing];
  async function request(path, body, method) {
    if (method === 'PATCH') {
      assert.equal(path, 'zones/zone/rulesets/set/rules/br');
      Object.assign(rules[0], body);
      return;
    }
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
    await ensureCountryBlock(request, true);
    await ensureCountryBlock(request, true);
    assert.equal(await ensureCountryBlock(request), 'account');
    assert.deepEqual(rules.slice(1), old);
    assert.equal(rules[0].expression, '(http.host in {"aidamsrib.com" "www.aidamsrib.com"} and ip.src.country in {"CN" "RU" "IN"} and not (cf.verified_bot_category eq "Page Preview" and http.request.method in {"GET" "HEAD"} and http.request.uri.path in {"/" "/assets/social.jpg"}))');
    assert.equal(rules[0].action, 'block');
  }
});

test('rejects missing, disabled, altered or lower priority blocks', async () => {
  const { request, rules } = mockCloudflare();
  await assert.rejects(ensureCountryBlock(request));
  await ensureCountryBlock(request, true);
  const [rule] = rules;
  for (const change of [{ enabled: false }, { action: 'log' }, { expression: 'false' }]) {
    await assert.rejects(ensureCountryBlock(mockCloudflare([{ ...rule, ...change }]).request));
  }
  rules.unshift({ action: 'skip' });
  await assert.rejects(ensureCountryBlock(request));
});

test('upgrades the original Brazil block in place without creating a second block', async () => {
  const original = {
    id: 'br', description: 'Block outside Brazil', action: 'block', enabled: true,
    expression: '(http.host in {"aidamsrib.com" "www.aidamsrib.com"} and ip.src.country ne "BR")'
  };
  const { request, rules } = mockCloudflare([original, { action: 'log' }]);
  await ensureCountryBlock(request, true);
  await ensureCountryBlock(request, true);
  assert.equal(rules.length, 2);
  assert.equal(rules[0].description, 'AIdam’s Rib - CN, RU, IN');
  assert.equal(rules[1].action, 'log');
});

test('detects an older Brazil-only rule that would still block visitors', async () => {
  const { request, rules } = mockCloudflare();
  await ensureCountryBlock(request, true);
  const legacy = { ...rules[0], id: 'br', expression: rules[0].expression.replace(
    'ip.src.country in {"CN" "RU" "IN"}', 'ip.src.country ne "BR"') };
  rules.push(legacy);
  await assert.rejects(ensureCountryBlock(request), /regra antiga/);
  await ensureCountryBlock(mockCloudflare([legacy]).request, true);
});
