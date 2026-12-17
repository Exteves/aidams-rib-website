import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, statSync } from 'node:fs';
import { resolve, sep } from 'node:path';

test('Pages publishes only public/', () => {
  const config = JSON.parse(readFileSync('wrangler.jsonc', 'utf8'));
  assert.equal(config.pages_build_output_dir, './public');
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
    if (ref.startsWith('https://') || ref.startsWith('mailto:')) continue;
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

test('Yew renders the order form before hydration and produces a matching WebAssembly bundle', () => {
  const html = readFileSync('public/index.html', 'utf8');
  assert.match(html, /id="encomendar"/);
  assert.match(html, /href="mailto:[^"]+subject=/);
  assert.match(html, /R\$ 10 por carta/);
  assert.match(html, /Subtotal: R\$ 300<\/output>/);
  const [, module] = html.match(/src="(pkg\/aidamsrib-[a-f0-9]+)-init\.js"/);
  const entry = readFileSync('public/' + module + '-init.js', 'utf8');
  assert.ok(entry.includes('./' + module.slice(4) + '.js'));
  const js = readFileSync('public/' + module + '.js', 'utf8');
  assert.ok(js.includes(module.slice(4) + '_bg.wasm'));
  assert.ok(WebAssembly.validate(readFileSync('public/' + module + '_bg.wasm')));
});

test('Pages restricts scripts, framing and browser capabilities on every path', () => {
  const [global, home] = readFileSync('public/_headers', 'utf8').trim().split(/\r?\n\r?\n/);
  assert.match(home, /^\/\s+Cache-Control: .*no-transform/);
  const [pattern, ...lines] = global.split('\n');
  assert.equal(pattern, '/*');
  const headers = Object.fromEntries(lines.map(line => line.trim().split(': ')));
  const csp = headers['Content-Security-Policy'].split('; ');
  for (const policy of ["default-src 'none'", "script-src 'self' 'wasm-unsafe-eval'",
    "frame-ancestors 'none'", "base-uri 'none'", "form-action 'none'"]) {
    assert.ok(csp.includes(policy), policy);
  }
  assert.equal(headers['X-Frame-Options'], 'DENY');
  assert.equal(headers['X-Content-Type-Options'], 'nosniff');
  assert.equal(headers['Referrer-Policy'], 'no-referrer');
  assert.match(headers['Strict-Transport-Security'], /^max-age=15552000$/);
  for (const feature of ['camera', 'microphone', 'geolocation']) {
    assert.ok(headers['Permissions-Policy'].includes(feature + '=()'));
  }
  const html = readFileSync('public/index.html', 'utf8');
  assert.doesNotMatch(html, /<script(?![^>]*\bsrc=)|\son\w+=|\sstyle=/i);
});

test('the Até Adão gallery uses the collectible format on both sides', () => {
  for (const face of ['seamstress', 'journalist', 'farmer', 'back']) {
    const svg = readFileSync(`public/assets/${face}.svg`, 'utf8');
    assert.match(svg, /<svg [^>]*viewBox="0 0 360 503"/, face);
    if (face === 'back') continue;
    for (const icon of ['profissao', 'aparencia', 'vida', 'conquista']) {
      assert.ok(svg.includes(`class="icon-${icon}"`), `${face}: ${icon}`);
    }
  }
});

test('link previews work from the static head without JavaScript', () => {
  const head = readFileSync('public/index.html', 'utf8').split('</head>')[0];
  const tags = Object.fromEntries([...head.matchAll(/<meta (?:property|name)="([^"]+)" content="([^"]+)">/g)]
    .map(([, key, value]) => [key, value]));
  assert.equal(tags['og:url'], 'https://aidamsrib.com/');
  assert.ok(head.includes(`<link rel="canonical" href="${tags['og:url']}">`));
  assert.equal(tags['og:type'], 'website');
  assert.equal(tags['og:title'], head.match(/<title>(.+)<\/title>/)[1]);
  assert.equal(tags['og:description'], tags.description);
  assert.equal(tags['twitter:card'], 'summary_large_image');
  for (const key of ['title', 'description', 'image', 'image:alt']) {
    assert.ok(tags['og:' + key]);
    assert.equal(tags['twitter:' + key], tags['og:' + key]);
  }
  assert.equal(tags['og:image'], 'https://aidamsrib.com/assets/social.jpg');
  assert.equal(tags['og:image:type'], 'image/jpeg');
  const jpeg = readFileSync('public/assets/social.jpg');
  assert.equal(jpeg.readUInt16BE(0), 0xffd8);
  const frame = jpeg.indexOf(Buffer.from([0xff, 0xc0]));
  assert.ok(frame > 0);
  assert.equal(jpeg.readUInt16BE(frame + 5), Number(tags['og:image:height']));
  assert.equal(jpeg.readUInt16BE(frame + 7), Number(tags['og:image:width']));
});

test('the showcase links to all four full-size screenshots before hydration', () => {
  const html = readFileSync('public/index.html', 'utf8');
  assert.ok(html.includes('href="#vitrine"'));
  const section = html.split('id="vitrine"')[1].split('</section>')[0];
  for (const name of ['leque', 'arvore', 'perfil', 'tempo']) {
    const path = 'assets/vitrine/' + name + '.jpg';
    assert.ok(section.includes('href="' + path + '"'));
    const jpeg = readFileSync('public/' + path);
    assert.equal(jpeg.readUInt16BE(0), 0xffd8);
    assert.ok(jpeg.length < 300_000);
  }
  assert.ok(section.includes('src="assets/vitrine/leque.jpg"'));
});

test('the deployed stylesheet matches the current gallery and changes URL with its content', async () => {
  const { createHash } = await import('node:crypto');
  const css = readFileSync('public/site.css');
  const version = createHash('sha256').update(css).digest('hex').slice(0, 12);
  const file = `site-${version}.css`;
  const html = readFileSync('public/index.html', 'utf8');
  assert.ok(html.includes(`href="${file}"`));
  assert.deepEqual(readFileSync('public/' + file), css);
  const picker = html.split('class="screen-picker"')[1].split('</ul>')[0];
  assert.equal(picker.match(/<li>/g).length, 4);
});
