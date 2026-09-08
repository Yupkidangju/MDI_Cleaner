import test from 'node:test';
import assert from 'node:assert/strict';
import { breadcrumbItems, parentPath } from '../src/lib/path-navigation.js';
test('UNC와 extended UNC는 share root와 절대 경로를 보존한다', () => {
  for (const path of ['\\\\server\\share\\folder', '\\\\?\\UNC\\server\\share\\folder']) {
    assert.deepEqual(breadcrumbItems(path).map(item => item.path), ['\\\\server\\share', '\\\\server\\share\\folder']);
    assert.equal(parentPath(path), '\\\\server\\share');
  }
  assert.equal(parentPath('\\\\server\\share'), '');
  assert.equal(parentPath('C:\\folder'), 'C:\\');
  assert.equal(parentPath('C:\\'), '');
});
