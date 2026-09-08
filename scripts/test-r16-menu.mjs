import { createRequire } from 'node:module';
import { mkdir, writeFile } from 'node:fs/promises';
import { resolve } from 'node:path';
const { chromium } = createRequire(import.meta.url)(process.env.MDI_PLAYWRIGHT_MODULE || 'playwright');
const output = resolve('artifacts/r16-menu', new Date().toISOString().replace(/[:.]/g,'-'));
await mkdir(output, { recursive:true });
const browser = await chromium.launch({channel:'msedge',headless:true});
const page = await browser.newPage();
const errors=[];
page.on('pageerror', error=>errors.push(String(error)));
const result={status:'running',browserVersion:browser.version(),checks:[]};
const check=(name,passed)=>{result.checks.push({name,passed});if(!passed)throw new Error(name);};
try {
  await page.goto('http://127.0.0.1:1436/tests/browser/menu-harness.html');
  await page.waitForFunction(()=>document.getElementById('result').textContent !== 'running');
  result.domHarness=JSON.parse(await page.locator('#result').textContent());
  check('DOM component matrix',result.domHarness.status==='passed');
  const open=async disabled=>{
    await page.evaluate(disabled=>{
      document.getElementById('invoker').focus(); window.r16Calls=0;
      window.__mdi_ctxmenu({preventDefault(){},clientX:20,clientY:80},disabled.map((value,index)=>({label:`key-${index}`,disabled:value,action(){window.r16Calls++;}})));
    },disabled);
    await page.waitForFunction(()=>document.activeElement?.closest('[role="menu"]'));
  };
  const active=()=>page.evaluate(()=>document.activeElement.textContent.trim());
  await open([true,false,true,false,true]);
  check('trusted initial',await active()==='key-1');
  await page.keyboard.press('ArrowDown');check('trusted down skip',await active()==='key-3');
  await page.keyboard.press('ArrowDown');check('trusted down wrap',await active()==='key-1');
  await page.keyboard.press('ArrowUp');check('trusted up wrap',await active()==='key-3');
  await page.keyboard.press('Escape');check('trusted escape restore',await page.locator('#invoker').evaluate(el=>el===document.activeElement));
  await open([true,true]);
  await page.keyboard.press('Enter');check('trusted disabled Enter blocked',await page.evaluate(()=>window.r16Calls===0));
  await page.keyboard.press('Escape');check('trusted all-disabled escape',await page.locator('#invoker').evaluate(el=>el===document.activeElement));
  await open([false]);await page.keyboard.press('Enter');
  check('trusted action restores focus',await page.evaluate(()=>window.r16Calls===1&&document.activeElement.id==='invoker'));
  check('no page exceptions',errors.length===0);
  result.status='passed';
  await page.screenshot({path:resolve(output,'menu.png'),fullPage:true});
}catch(error){result.status='failed';result.error=String(error);process.exitCode=1;}
finally{result.errors=errors;result.completedAt=new Date().toISOString();await writeFile(resolve(output,'result.json'),JSON.stringify(result,null,2),'utf8');await browser.close();}
console.log(JSON.stringify({output,...result}));
