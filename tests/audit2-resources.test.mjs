import test from 'node:test';
import assert from 'node:assert/strict';
import { createAsyncSemaphore } from '../src/lib/async-semaphore.js';
import { createSearchSessionStore } from '../src/lib/search-session-store.js';

test('thumbnail owner dispose는 대기 요청을 제거하고 pending 상한을 지킨다', async () => {
  const semaphore = createAsyncSemaphore(1, 2);
  let release;
  const barrier = new Promise(resolve => { release = resolve; });
  const first = semaphore.run(() => barrier);
  let alive = true;
  let staleCalls = 0;
  const pending = [0, 1].map(() => semaphore.run(() => { staleCalls++; }, () => alive).catch(error => error.message));
  await assert.rejects(semaphore.run(() => {}), /ASYNC_QUEUE_FULL/);
  alive = false;
  semaphore.prune();
  assert.equal(semaphore.stats().queued, 0);
  release();
  await first;
  assert.deepEqual(await Promise.all(pending), ['ASYNC_TASK_CANCELLED', 'ASYNC_TASK_CANCELLED']);
  assert.equal(staleCalls, 0);
});

test('비활성 탭 close도 저장된 검색 ID를 취소하고 늦은 save를 거부한다', () => {
  const cancelled = [];
  const store = createSearchSessionStore(id => cancelled.push(id));
  store.save('inactive', 'left', { activeSearchId: 'search-a', searchRunning: true });
  store.closeTab('inactive');
  assert.deepEqual(cancelled, ['search-a']);
  assert.equal(store.has('inactive', 'left'), false);
  assert.equal(store.save('inactive', 'left', {}), false);
});
