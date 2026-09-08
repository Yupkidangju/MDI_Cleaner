import { mount, tick } from 'svelte';
import ContextMenu from '../../src/components/ContextMenu.svelte';

mount(ContextMenu, {target: document.getElementById('app')});
const invoker = document.getElementById('invoker');
const checks = [];
const settle = async () => { await tick(); await new Promise(requestAnimationFrame); await tick(); };
const assert = (name, ok) => { checks.push({name, passed: !!ok}); if (!ok) throw new Error(name); };
const key = async value => { document.activeElement.dispatchEvent(new KeyboardEvent('keydown', {key:value,bubbles:true,cancelable:true})); await settle(); };
const active = () => document.activeElement.textContent.trim();
let calls = 0;
const open = async disabled => {
  invoker.focus();
  window.__mdi_ctxmenu({preventDefault(){}, clientX:10,clientY:50}, disabled.map((value,index)=>({label:`item-${index}`,disabled:value,action(){calls++;}})));
  await settle();
};
try {
  await open([true,false,true,false,true]);
  assert('initial skips disabled first', active()==='item-1');
  await key('ArrowDown'); assert('down skips disabled middle',active()==='item-3');
  await key('ArrowDown'); assert('down wraps disabled last',active()==='item-1');
  await key('ArrowUp'); assert('up wraps disabled first',active()==='item-3');
  await key('Home'); assert('home',active()==='item-1');
  await key('End'); assert('end',active()==='item-3');
  document.querySelector('[role="menuitem"]:disabled').click();
  assert('disabled click does not execute',calls===0);
  await key('Escape'); assert('escape restores invoker',document.activeElement===invoker);
  await open([true,true]); assert('all disabled focuses menu',document.activeElement.getAttribute('role')==='menu');
  await key('ArrowDown'); assert('all disabled stays reachable',document.activeElement.getAttribute('role')==='menu');
  await key('Enter'); assert('all disabled enter does not execute',calls===0);
  await key('Escape'); assert('all disabled escape',document.activeElement===invoker);
  await open([false]); document.activeElement.click(); await settle();
  assert('action closes and restores',calls===1 && document.activeElement===invoker);
  await open([false]); document.body.click(); await settle();
  assert('outside closes and restores',document.activeElement===invoker && !document.querySelector('[role="menu"]'));
  document.getElementById('result').textContent=JSON.stringify({status:'passed',checks},null,2);
} catch(error) {
  document.getElementById('result').textContent=JSON.stringify({status:'failed',error:String(error),checks},null,2);
}
