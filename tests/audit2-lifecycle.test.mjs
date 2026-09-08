import test from 'node:test';
import assert from 'node:assert/strict';
import { createPaneJobRegistry } from '../src/lib/pane-job-registry.js';
import { closeTabTransaction } from '../src/lib/tab-close-transaction.js';

test('close ACK barrier 중 반대 pane 신규 job을 거부하고 취소된 job만 detach한다', async () => {
  const registry = createPaneJobRegistry();
  registry.start('a:left', 'old');
  let release;
  const barrier = new Promise(resolve => { release = resolve; });
  const closing = closeTabTransaction({ tabId: 'a', registry, cancelJob: () => barrier, timeoutMs: 1000 });
  const admitted = registry.start('a:right', 'new');
  registry.finishCancelled('old');
  release();
  await closing;
  assert.equal(admitted, false);
  assert.equal(registry.snapshotJob('old'), null);
});

test('응답 없는 cancel ACK도 전체 deadline에서 실패하고 owner를 보존한다', async () => {
  const registry = createPaneJobRegistry();
  registry.start('a:left', 'old');
  let release;
  const ack = new Promise(resolve => { release = resolve; });
  const closing = closeTabTransaction({ tabId: 'a', registry, cancelJob: () => ack, timeoutMs: 10 });
  const outcome = await Promise.race([
    closing.then(() => 'closed', error => error.message),
    new Promise(resolve => setTimeout(() => resolve('STILL_PENDING'), 200)),
  ]);
  registry.finishCancelled('old');
  release();
  await closing.catch(() => {});
  assert.match(outcome, /TIMEOUT/);
  assert.ok(registry.snapshotJob('old'));
  assert.equal(registry.start('a:right', 'new'), true);
});
