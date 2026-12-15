import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, statSync } from 'node:fs';
import { resolve, sep } from 'node:path';

test('production serves only the two protected hostnames and the public directory', () => {
  const config = JSON.parse(readFileSync('wrangler.jsonc', 'utf8'));
  assert.equal(config.name, 'aidams-rib-website');
  assert.equal(config.workers_dev, false);
  assert.equal(config.preview_urls, false);
  assert.deepEqual(config.assets, { directory: './public' });
  assert.deepEqual(config.routes, ['aidamsrib.com', 'www.aidamsrib.com'].map(pattern =>
    ({ pattern, custom_domain: true })));
});

test('local links, card images, scripts, stylesheets and fonts exist', () => {
  const root = resolve('public');
  const html = readFileSync('public/index.html', 'utf8');
  const refs = [...html.matchAll(/(?:href|src)="([^"]+)"/g)].map(match => match[1]);
  for (const file of refs.filter(name => name.endsWith('.css'))) {
    const css = readFileSync(resolve(root, file), 'utf8');
    for (const [, url] of css.matchAll(/url\(['"]?([^)'"]+)/g)) refs.push(url);
  }
  refs.push('assets/back.svg');
  for (const ref of refs) {
    if (ref.startsWith('https://')) continue;
    if (ref.startsWith('#')) {
      assert.ok(html.includes('id="' + ref.slice(1) + '"'), ref);
      continue;
    }
    const path = resolve(root, ref);
    assert.ok(path.startsWith(root + sep), ref);
    const file = statSync(path);
    assert.ok(file.isFile() && file.size > 0, ref);
  }
});
