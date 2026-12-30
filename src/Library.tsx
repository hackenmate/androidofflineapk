import {useEffect,useState} from 'react'
import {invoke} from '@tauri-apps/api/core'
import {native,type Device} from './bridge'
import {initial,type Profile} from './Games'
type PC={cpu:string,threads:number,gpu:string,ram:number,width:number,hz:number,free:number}
function tune(pc:PC){
 const low=pc.ram<8||pc.threads<4||!pc.gpu||/basic display|adaptador de pantalla básico/i.test(pc.gpu)
 const high=!low&&pc.ram>=16&&pc.threads>=8&&pc.width>=1920
 const maxSize=low?720:high?0:1440
 const fps=low||pc.hz<59?30:high&&pc.hz>=120?120:high&&pc.hz>=90?90:60
 const rate=low?8:high?(fps>60?32:20):12
 return {maxSize,fps,rate,codec:'h264',wide:low?'1280x720':high&&pc.width>=2560?'2560x1440':'1920x1080'}
}
export function usePC(configure:(f:(p:Profile)=>Profile)=>void){
 const [pc,save]=useState<PC>()
 const [error,fail]=useState('')
 useEffect(()=>{
  if(!native)return
  let active=true
  invoke<PC>('hardware').then(data=>{
   if(!active)return
   save(data)
   configure(p=>p===initial?{...p,...tune(data),wide:''}:p)
  }).catch(()=>{if(active)fail('Detección incompleta. Puedes ajustar la calidad en Conexión.')})
  return ()=>{active=false}
 },[])
 return {pc,error,apply:()=>{if(pc)configure(p=>({...p,...tune(pc),wide:p.wide?tune(pc).wide:''}))}}
}
export function Library({device,demo,system,locked,back}:{device?:Device,demo:boolean,system:ReturnType<typeof usePC>,locked:boolean,back:()=>void}){
 const {pc,error,apply}=system
 const [items,list]=useState<string[]>([]),[selected,pick]=useState(''),[query,search]=useState('')
 const [apk,setApk]=useState(true),[saves,setSaves]=useState(true)
 const [status,show]=useState(''),[working,busy]=useState(false)
 const serial=native&&!demo&&device?.transport==='USB'&&device.state==='device'?device.serial:''
 const filtered=items.filter(i=>i.toLowerCase().includes(query.trim().toLowerCase()))
 const scan=async()=>{
  if(!serial)return
  busy(true);show('Consultando el teléfono…');pick('');list([]);search('')
  try{const ids=await invoke<string[]>('installed',{serial});list(ids);show(ids.length+' aplicaciones de usuario. Selecciona el juego que quieras copiar.')}
  catch(e){show(String(e))}finally{busy(false)}
 }
 useEffect(()=>{void scan()},[serial])
 const copy=async()=>{
  if(!serial||!selected||working)return
  busy(true);show('Copiando '+selected+'… Mantén la app abierta y el USB conectado.')
  try{show(await invoke<string>('import_game',{serial,package:selected,apk,saves}))}
  catch(e){show(String(e))}finally{busy(false)}
 }
 const preset=pc&&tune(pc)
 return <div style={{display:'grid',gap:16,overflowWrap:'anywhere'}}>
 <div className="page-head"><div><h1>Biblioteca USB</h1><p>Guarda una copia local de tus juegos y partidas.</p></div><button className="secondary" onClick={back}>Conexión</button></div>
 <section className="card">
 <div className="card-title"><h2>Rendimiento de esta PC</h2><button className="quiet" disabled={!pc||locked} onClick={()=>{apply();show('Perfil recomendado aplicado.')}}>Aplicar recomendación</button></div>
 {pc&&preset?<><p>{pc.cpu} · {pc.threads} hilos · {pc.ram} GB RAM</p><p>{pc.gpu||'GPU sin identificar'} · {pc.hz>1?pc.hz+' Hz':'Frecuencia desconocida'} · {pc.free} GB libres</p>
 <p className="mint">Recomendado · {preset.maxSize||'Original'} · {preset.fps} FPS · {preset.rate} Mbps</p></>:<p>{error||(native?'Detectando hardware…':'Disponible en Windows')}</p>}
 </section>
 <section className="card gaming">
 <div className="card-title"><h2>{serial?device?.model:'Teléfono de origen'}</h2><button className="secondary" disabled={!serial||working} onClick={scan}>Actualizar lista</button></div>
 {!serial?<p>En Conexión, selecciona un teléfono autorizado por USB. La demostración no copia archivos.</p>:<>
 <input aria-label="Buscar paquete" placeholder="Buscar paquete, por ejemplo minecraft" value={query} disabled={working} onChange={e=>{search(e.target.value);pick('')}}/>
 <select aria-label="Juego o aplicación" value={selected} disabled={working} onChange={e=>pick(e.target.value)}>
 <option value="">{filtered.length?'Selecciona una aplicación':'Sin resultados'}</option>
 {filtered.map(id=><option key={id} value={id}>{id==='com.mojang.minecraftpe'?'Minecraft · ':''}{id}</option>)}</select>
 <label><input type="checkbox" checked={apk} disabled={working} onChange={e=>setApk(e.target.checked)}/> Aplicación y componentes APK</label>
 <label><input type="checkbox" checked={saves} disabled={working} onChange={e=>setSaves(e.target.checked)}/> Partidas accesibles</label>
 <button className="primary" disabled={!selected||working||(!apk&&!saves)} onClick={copy}>Importar a esta PC</button></>}
 <div role="status" aria-live="polite">{status}</div>
 <p>Se buscan mundos externos de Minecraft y carpetas saves, Saves o Saved/SaveGames. Los datos privados y las licencias quedan en el teléfono. Esta fase guarda respaldos y todavía no ejecuta juegos.</p>
 <button className="secondary" disabled={!native||demo||working} onClick={()=>invoke('open_library').catch(e=>show(String(e)))}>Abrir carpeta de copias</button>
 </section></div>
}
