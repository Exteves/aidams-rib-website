// Deployment tooling only. No credentials or server code are served to visitors.
import { readFileSync } from 'node:fs';
import { execFileSync } from 'node:child_process';

const config = JSON.parse(readFileSync(new URL('./wrangler.jsonc', import.meta.url)));
const domain = 'aidamsrib.com';
const phase = 'http_request_firewall_custom';
const rule = {
  description: 'AIdam’s Rib - Brasil',
  expression: '(http.host in {"aidamsrib.com" "www.aidamsrib.com"} and ip.src.country ne "BR")',
  action: 'block',
  enabled: true
};

async function api(path, body) {
  const response = await fetch('https://api.cloudflare.com/client/v4/' + path, {
    method: body ? 'POST' : 'GET',
    headers: {
      Authorization: 'Bearer ' + process.env.CLOUDFLARE_API_TOKEN,
      'Content-Type': 'application/json'
    },
    body: body && JSON.stringify(body)
  });
  const data = await response.json();
  if (!response.ok || !data.success) throw new Error(JSON.stringify(data.errors));
  return data.result;
}

export async function ensureBrazilOnly(request, install = false) {
  const [zone] = await request('zones?name=' + domain + '&status=active');
  if (zone?.name !== domain || zone.status !== 'active') throw new Error('Zona inativa ou ausente.');
  const base = 'zones/' + zone.id + '/rulesets';
  const entrypoint = base + '/phases/' + phase + '/entrypoint';
  if (install) {
    const sets = await request(base);
    const set = sets.find(s => s.phase === phase && s.kind === 'zone');
    if (!set) {
      await request(base, { name: 'Custom rules', kind: 'zone', phase, rules: [rule] });
    } else {
      const { rules = [] } = await request(entrypoint);
      if (!rules.some(r => r.description === rule.description || r.expression === rule.expression)) {
        await request(base + '/' + set.id + '/rules', { ...rule, position: { index: 1 } });
      }
    }
  }
  const first = (await request(entrypoint)).rules?.[0];
  if (first?.expression !== rule.expression || first.action !== 'block' || first.enabled !== true) {
    throw new Error('A primeira regra ativa deve bloquear acessos de fora do Brasil. Confira o WAF.');
  }
  return zone.account.id;
}

if (import.meta.main) {
  const command = process.argv[2];
  if (!['install', 'check', 'deploy'].includes(command)) throw new Error('Use install, check ou deploy.');
  if (!process.env.CLOUDFLARE_API_TOKEN) throw new Error('Defina CLOUDFLARE_API_TOKEN.');
  if (config.workers_dev !== false || config.preview_urls !== false ||
      config.routes.length !== 2 || ![domain, 'www.' + domain].every(host =>
        config.routes.some(route => route.custom_domain && route.pattern === host))) {
    throw new Error('Configuração de domínios incompatível com a regra de acesso.');
  }
  const account = await ensureBrazilOnly(api, command === 'install');
  console.log('Regra de bloqueio verificada.');
  if (command === 'deploy') {
    execFileSync('node_modules/.bin/wrangler', ['deploy'], {
      stdio: 'inherit', env: { ...process.env, CLOUDFLARE_ACCOUNT_ID: account }
    });
  }
}
