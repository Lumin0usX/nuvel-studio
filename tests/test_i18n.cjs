// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 Lumin0usX

const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const {spawnSync} = require('node:child_process');
const root = path.resolve(__dirname, '..');
const source = fs.readFileSync(path.join(root, 'ui/i18n.js'), 'utf8');
const languages = ['en', 'th', 'ja', 'zh-CN'];
const catalog = Object.fromEntries(languages.map(language => [language, JSON.parse(fs.readFileSync(path.join(root, 'ui/locales', language + '.json'), 'utf8'))]));

function payload(language) {
  if (process.env.NUVEL_LOCALE_TEST_BIN) {
    const result = spawnSync(process.env.NUVEL_LOCALE_TEST_BIN, [language], {encoding: 'utf8'});
    assert.equal(result.status, 0, result.stderr);
    return JSON.parse(result.stdout);
  }
  // Fake the API transport; Rust tests independently validate its catalogs.
  const aliases = Object.create(null), messages = catalog[language];
  for (const locale of ['th', 'en', language]) for (const key of Object.keys(catalog[locale]).sort()) {
    const text = catalog[locale][key];
    if (!Object.hasOwn(messages, text) && !Object.hasOwn(aliases, text)) aliases[text] = key;
  }
  return {language, languages, messages, aliases};
}
function boot(extra = {}) {
  const context = {window: {}, ...extra};
  vm.createContext(context); vm.runInContext(source, context);
  return context.window.StudioI18n;
}
const expected = {en:['Settings','Video','Saved 3 images'], th:['การตั้งค่า','วิดีโอ','บันทึกแล้ว 3 ภาพ'], ja:['設定','動画','3 枚を保存しました'], 'zh-CN':['设置','视频','已保存 3 张图片']};

(async () => {
  const calls = [], i18n = boot(), modes = i18n.translatedValues({video:'วิดีโอ'});
  const request = async (method, language) => {calls.push([method, language]); return payload(language);};
  assert.equal(i18n.ready, false);
  for (const language of languages) {
    assert.equal(await i18n.load(language, request), true);
    assert.equal(i18n.ready, true);
    assert.equal(i18n.t('Settings'), expected[language][0]);
    assert.equal(i18n.t('การตั้งค่า'), expected[language][0]);
    assert.equal(modes.video, expected[language][1]);
    assert.equal(i18n.t('Saved {count} images',{count:3}), expected[language][2]);
    assert.ok(i18n.t('Saved {count} completed files in the destination folder.',{count:3}).includes('3'));
    assert.equal(i18n.backend('ERROR: ExampleClip title [123].mp4'), 'ERROR: ExampleClip title [123].mp4');
    assert.deepEqual(Object.keys(catalog[language]).sort(), Object.keys(catalog.th).sort());
    for (const [key,value] of Object.entries(catalog[language])) {
      assert.ok(value, language + ': empty ' + key);
      if (language !== 'th') assert.ok(!/[\u0e00-\u0e7f]/.test(value), language + ': Thai copy leaked into ' + key);
      assert.ok(!value.includes('???'), 'Broken encoding in ' + key);
      assert.deepEqual(value.match(/\{\w+\}/g)?.sort() || [], key.match(/\{\w+\}/g)?.sort() || []);
    }
  }
  assert.deepEqual(calls, languages.map(language => ['translations', language]));
  assert.equal(await i18n.load('unknown', request), false);
  assert.equal(i18n.language, 'zh-CN');
  await i18n.load('en', request); assert.equal(calls.length, 4, 'A loaded language should be cached');
  assert.equal(i18n.backend('ไม่เกิน 1080p'), 'Up to 1080p');
  assert.equal(i18n.backend('ด้านยาวไม่เกิน 2048px'), 'Long edge up to 2048px');
  assert.equal(i18n.backend('ภาพจาก example.com (4 ภาพ)'), 'Images from example.com (4 images)');
  assert.equal(i18n.backend('ดาวน์โหลดไม่สำเร็จ\n\nรายละเอียด: ERROR: original diagnostic'), 'Download failed\n\nDetails: ERROR: original diagnostic');
  assert.equal(i18n.backend('ภาพเคลื่อนไหวใหญ่เกินไปสำหรับการย่อ เลือกคุณภาพต้นฉบับ\nos error 5'), 'Animation is too large to resize. Choose original quality.\nos error 5');
  await i18n.load('th', request);
  assert.equal(i18n.backend('Could not start yt-dlp. Check the installed media engines.'), 'เปิด yt-dlp ไม่ได้ ตรวจว่าติดตั้งไว้แล้ว');
  assert.equal(i18n.backend('Completed originals remain in C:\\ไทย\nThe media engine timed out.\n\nรายละเอียด: ERROR: raw'), 'ไฟล์ต้นฉบับที่โหลดเสร็จยังอยู่ใน C:\\ไทย\nตัวดาวน์โหลดหรือแปลงไฟล์ใช้เวลานานเกินไป\n\nรายละเอียด: ERROR: raw');
  assert.equal(i18n.backend('Could not connect to the app'),'เชื่อมต่อกับแอปไม่สำเร็จ');

  // Network/malformed responses leave the previous language usable and retryable.
  const retry = boot();
  await assert.rejects(retry.load('en', async () => {throw new Error('offline');}), /offline/);
  assert.equal(retry.ready, false);
  await assert.rejects(retry.load('en', async () => ({...payload('en'), messages: []})), /Could not load/);
  await retry.load('en', request);
  await assert.rejects(retry.load('ja', async () => payload('th')), /Could not load/);
  assert.equal(retry.language, 'en'); assert.equal(retry.t('Settings'), 'Settings');

  // A late response or error from an older selection cannot overwrite the latest.
  const racing = boot(), pending = new Map();
  const delayed = (method, language) => new Promise((resolve, reject) => pending.set(language, {resolve, reject}));
  const older = racing.load('ja', delayed), newer = racing.load('en', delayed);
  pending.get('en').resolve(payload('en')); assert.equal(await newer, true);
  pending.get('ja').resolve(payload('ja')); assert.equal(await older, false);
  assert.equal(racing.language, 'en');
  const failedOld = racing.load('zh-CN', delayed), newest = racing.load('th', delayed);
  pending.get('th').resolve(payload('th')); await newest;
  pending.get('zh-CN').reject(new Error('obsolete request')); assert.equal(await failedOld, false);
  assert.equal(racing.language, 'th');

  // Capture authored DOM before the first catalog; never translate later media titles.
  const text = (value, excluded = false) => ({textContent:value, isConnected:true, parentElement:{closest:() => excluded}});
  const authored = text('  การตั้งค่า  '), excluded = text('การตั้งค่า', true), counter = text('initial runtime counter'), nodes = [authored, excluded, counter];
  const attributes = {title:'การตั้งค่า', placeholder:'initial runtime counter'};
  const element = {isConnected:true, closest:() => false, getAttribute:key => attributes[key] ?? null, setAttribute:(key,value) => {attributes[key] = value;}};
  const document = {documentElement:{}, createTreeWalker:() => {let index = 0; return {nextNode:() => nodes[index++] || null};}};
  const dom = boot({document, NodeFilter:{SHOW_TEXT:4}});
  dom.capture({querySelectorAll:() => [element]});
  counter.textContent = '42'; attributes.placeholder = '42';
  await dom.load('ja', request); dom.translateStatic();
  assert.equal(authored.textContent, '  設定  '); assert.equal(attributes.title, '設定');
  assert.equal(counter.textContent, '42'); assert.equal(attributes.placeholder, '42');
  const mediaTitle = text('การตั้งค่า'); nodes.push(mediaTitle);
  await dom.load('en', request); dom.translateStatic();
  assert.equal(authored.textContent, '  Settings  '); assert.equal(mediaTitle.textContent, 'การตั้งค่า');
  assert.equal(excluded.textContent, 'การตั้งค่า'); assert.equal(document.documentElement.lang, 'en');

  // The actual settings handler persists a language only after its API catalog loads.
  const app = fs.readFileSync(path.join(root, 'ui/studio.js'),'utf8');
  const start = app.indexOf("$('language').addEventListener('change'"), end = app.indexOf("$('theme').addEventListener", start);
  let change; const select = {value:'en', addEventListener:(_,handler) => {change = handler;}}, feedback = {};
  const saved = [], handler = {window:{StudioI18n:boot()}, appearance:{language:'th'},
    $:id => id === 'language' ? select : feedback, api:request, t:message => message,
    applyLanguage() {}, saveDevicePreferences:async () => {saved.push(handler.appearance.language); return {};},
    translateBackend:message => message, toast() {}};
  vm.runInNewContext(app.slice(start,end), handler);
  await change(); assert.equal(handler.appearance.language, 'en'); assert.deepEqual(saved, ['en']);
  handler.api = async () => {throw new Error('offline');}; select.value = 'ja'; await change();
  assert.equal(handler.appearance.language, 'en'); assert.equal(select.value, 'en'); assert.deepEqual(saved, ['en']);
  for (const match of app.matchAll(/(['"])(?:\\.|(?!\1).)*?\1/g)) {
    if (!/[\u0e00-\u0e7f]/.test(match[0])) continue;
    const message = match[0].slice(1,-1).replace(/\\n/g,'\n');
    assert.ok(Object.hasOwn(catalog.th,message), 'Missing UI translation: '+message);
  }

  // Every fixed message the backend can show must exist in the catalogs.
  // Programming and packaging faults that no input or source can cause.
  const internal = new Set(['The NÜVEL interface is missing.','Missing source catalog.','Incomplete source catalog.','Unknown NÜVEL Studio operation.',
    'Invalid archive URL.','Engine output exceeded the limit.','The media engine progress pipe was unavailable.','The media engine diagnostic pipe was unavailable.']);
  const shown = new Set(), known = new Set(Object.values(catalog).flatMap(messages => [...Object.keys(messages)]).concat(Object.values(catalog.en), Object.values(catalog.th)));
  const sources = ['app.rs','archive.rs','cookies.rs','diagnostics.rs','files.rs'].concat(fs.readdirSync(path.join(root,'src/engine')).filter(name => name !== 'tests.rs').map(name => 'engine/' + name));
  for (const name of sources) {
    const code = fs.readFileSync(path.join(root,'src',name),'utf8').split('#[cfg(test)]\nmod tests {')[0].split('#[cfg(test)]\r\nmod tests {')[0];
    for (const [,message] of code.matchAll(/"((?:[^"\\\n]|\\.)*)"/g)) {
      // Sentences and Thai copy are shown; identifiers, arguments and codes are not.
      if (message.includes('{') || internal.has(message)) continue;
      if (/[\u0e00-\u0e7f]/.test(message) || /^[A-Z][^{}<>()\[\]=]* [^{}<>()\[\]=]*\.$/.test(message)) shown.add(name + ': ' + message);
    }
  }
  assert.ok(shown.size > 40, 'The backend messages were not found');
  assert.deepEqual([...shown].filter(entry => !known.has(entry.slice(entry.indexOf(': ') + 2))), [], 'Backend messages without a translation');
  console.log('i18n passed: Rust API catalogs, four locales, caching, races, retry, static DOM, persistence and placeholder coverage');
})().catch(error => {console.error(error); process.exitCode = 1;});
