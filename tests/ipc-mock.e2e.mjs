import { chromium } from 'playwright';
import assert from 'node:assert/strict';
import { resolve } from 'node:path';
import { pathToFileURL } from 'node:url';
const browser=await chromium.launch({executablePath:process.env.CHROMIUM_PATH||undefined,headless:true,args:['--no-sandbox','--disable-dev-shm-usage']});
try {
 const page=await browser.newPage({viewport:{width:1280,height:820}});
 await page.addInitScript(()=>{
   let s={running:false,serial:null,lastExit:null};window.calls=[];
   window.__TAURI_INTERNALS__={invoke:async (name,args)=>{
     window.calls.push({name,args});
     if(name==='engine_status')return {adb:true,scrcpy:true,detail:'Motor de prueba IPC'};
     if(name==='scan_devices')return [{serial:'MOCK-123',model:'Android IPC',transport:'USB',state:'device'},{serial:'MOCK-456',model:'Sin autorización IPC',transport:'USB',state:'unauthorized'}];
     if(name==='mirror_status')return s;
     if(name==='start_mirror'){s={running:true,serial:args.options.serial,lastExit:null};return s}
     if(name==='stop_mirror'){s={running:false,serial:null,lastExit:'Sesión cerrada'};return s}
     throw Error('Unexpected IPC: '+name)
   }};
 });
 await page.goto(pathToFileURL(resolve('preview-dist/index.html')).href);
 await page.getByText('Android IPC',{exact:true}).waitFor();
 await page.getByRole('button',{name:/Sin autorización IPC/}).click();
 assert(await page.getByRole('button',{name:'Abrir pantalla'}).isDisabled());
 await page.getByRole('button',{name:/Android IPC/}).click();
 await page.getByLabel('Resolución máxima').selectOption('720');
 await page.getByRole('button',{name:'60 FPS'}).click();
 await page.getByLabel('Audio').uncheck();
 await page.getByLabel('Teclado y ratón').uncheck();
 await page.getByRole('button',{name:'Abrir pantalla'}).click();
 await page.getByRole('heading',{name:'Pantalla iniciada'}).waitFor();
 const called=await page.evaluate(()=>window.calls.find(c=>c.name==='start_mirror'));
 assert.deepEqual(called.args.options,{serial:'MOCK-123',maxSize:720,fps:60,audio:false,control:false,mode:'normal',view:'auto',keys:[],width:0,height:0});
 await page.getByRole('button',{name:'Cerrar sesión'}).click();
 await page.getByRole('heading',{name:'Listo para iniciar'}).waitFor();
 assert(await page.evaluate(()=>window.calls.some(c=>c.name==='stop_mirror')));

 await page.getByText('Juegos y monitor',{exact:true}).first().click()
 await page.getByRole('button',{name:'Teclas táctiles'}).click()
 await page.getByLabel('Vista en el monitor',{exact:false}).selectOption('full')
 await page.getByLabel('Captura del juego').setInputFiles('src-tauri/icons/128x128.png')
 await page.getByLabel('Tecla',{exact:true}).selectOption('65')
 await page.locator('.board').click({position:{x:431,y:431}})
 await page.getByText('Guardar perfil').click()
 await page.getByText('Restablecer').click()
 await page.setViewportSize({width:1000,height:700})
 await page.getByText('Cargar perfil').click()
 await page.getByText('Volver al dispositivo').click()
 await page.getByLabel('Teclado y ratón').check()
 await page.getByRole('button',{name:'Abrir pantalla'}).click()
 await page.getByText('Pantalla iniciada').waitFor()
 const opts=await page.evaluate(()=>window.calls.filter(c=>c.name==='start_mirror').at(-1).args.options)
 assert.equal(opts.view,'full');assert.equal(opts.mode,'tap');assert.deepEqual(opts.keys,[{code:65,x:64,y:64}])
 console.log('PASS: native IPC mocked: scan, authorization, exact typed options, start and stop.');
} finally { await browser.close(); }
