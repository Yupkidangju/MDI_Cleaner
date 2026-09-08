import test from 'node:test';
import assert from 'node:assert/strict';
import { focusMenuItem } from '../src/lib/menu-focus.js';
test('menu skips disabled first/middle/last items and wraps both ways', () => {
  let active;
  const items = [true,false,true,false,true].map((disabled,index) => ({disabled,index,focus(){if(!disabled) active=this;}}));
  const menu = {querySelectorAll: () => items, focus(){active=this;}};
  focusMenuItem(menu); assert.equal(active.index,1);
  focusMenuItem(menu,'ArrowDown',active); assert.equal(active.index,3);
  focusMenuItem(menu,'ArrowDown',active); assert.equal(active.index,1);
  focusMenuItem(menu,'ArrowUp',active); assert.equal(active.index,3);
  focusMenuItem(menu,'Home',active); assert.equal(active.index,1);
  focusMenuItem(menu,'End',active); assert.equal(active.index,3);
  items.forEach(item => {item.disabled=true;});
  focusMenuItem(menu,'ArrowDown',active); assert.equal(active,menu);
});
