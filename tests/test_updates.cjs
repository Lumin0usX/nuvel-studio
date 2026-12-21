// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 Lumin0usX

const assert = require('node:assert/strict');
const fs = require('node:fs');
const vm = require('node:vm');
const source = fs.readFileSync(require('node:path').join(__dirname, '../ui/studio.js'), 'utf8');
const start = source.indexOf('function renderAppUpdate()');
const end = source.indexOf('\nasync function updateAction(', start);
assert.ok(start >= 0 && end > start);
const nodes = new Map();
const get = id => {
  if (!nodes.has(id)) nodes.set(id, {removeAttribute(name) {delete this[name];}});
  return nodes.get(id);
};
const context = vm.createContext({$:get, t:value => value, appUpdate:{}, updateMessages:{}, busy:false, connected:true});
vm.runInContext(source.slice(start, end), context);
for (const phase of ['downloading', 'verifying', 'ready', 'installing', 'available']) {
  context.appUpdate = {phase, current:'2.2.0', packaged:true, percent:50};
  vm.runInContext('renderAppUpdate()', context);
  assert.equal(get('cancel-update').hidden, !['downloading', 'verifying'].includes(phase), phase);
  assert.equal(get('install-update').hidden, phase !== 'ready', phase);
  if (phase === 'verifying') assert.equal(get('update-progress').value, undefined);
  if (['downloading', 'verifying', 'installing'].includes(phase)) assert.equal(get('check-update').disabled, true);
}
console.log('Updates passed: cancellation during verification, indeterminate progress and install state');
