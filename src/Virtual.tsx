import {useState,useEffect} from 'react'
import {invoke} from '@tauri-apps/api/core'
import {MonitorPlay,Play,RefreshCw} from 'lucide-react'
type Game={tag:string,id:string,count:number,saves:number}
type Report={sdk:boolean,avds:string[],games:Game[],invalid:number}
export function Virtual({active,enabled,ram,usb}:{active:boolean,enabled:boolean,ram:number,usb:()=>void}){
 const [report,set]=useState<Report>(),[name,choose]=useState(''),[tag,pick]=useState('')
 const [busy,lock]=useState(false),[message,say]=useState('')
 const memory=ram>=16?4096:ram>=8?3072:2048
 const game=report?.games.find(g=>g.tag===tag)
 async function refresh(){
  if(!enabled||busy)return
  lock(true);say('Buscando dispositivos virtuales y copias locales…')
  try{
   const r=await invoke<Report>('vm_status')
   r.games.sort((a,b)=>Number(b.tag.split('-').pop())-Number(a.tag.split('-').pop()))
   set(r);choose(v=>r.avds.includes(v)?v:r.avds[0]||'')
   pick(v=>r.games.some(g=>g.tag===v)?v:r.games[0]?.tag||'')
   say(r.invalid?r.invalid+' copias incompletas o inválidas omitidas.':'')
  }catch(e){say(String(e))}finally{lock(false)}
 }
 useEffect(()=>{if(active&&enabled)void refresh()},[active,enabled])
 async function act(op:'boot'|'play'|'restore'){
  if(!enabled||!name||busy)return
  lock(true);say(op==='boot'?'Iniciando Android… Puede tardar unos minutos.':op==='play'?'Comprobando instalación y abriendo el juego…':'Restaurando en carpetas nuevas…')
  try{say(await invoke<string>(op==='boot'?'vm_boot':'vm_game',op==='boot'?{name,memory}:{name,tag,restore:op==='restore'}))}
  catch(e){say(String(e))}finally{lock(false)}
 }
 return <div className="gaming" hidden={!active} style={{display:active?'grid':'none',overflowWrap:'anywhere'}}>
  <div className="page-head"><div><h1>Android virtual</h1><p>Ejecuta juegos compatibles en esta PC sin conectar el teléfono.</p></div>
  <button className="secondary" disabled={!enabled||busy} onClick={refresh}><RefreshCw size={16}/>Actualizar</button></div>
  {!enabled?<div className="notice">Disponible en Windows fuera del modo demostración.</div>:<>
  <section className="card">
  <div className="card-title"><h2>Dispositivo virtual</h2><MonitorPlay size={20}/></div>
  {report&&(!report.sdk||!report.avds.length)?<><p>{report.sdk?'Falta crear un dispositivo virtual.':'No se encontró Android Emulator.'}</p>
  <p>En Android Studio abre SDK Manager → SDK Tools e instala Android Emulator y Platform-Tools. En Device Manager crea un dispositivo x86_64 con Android 14. Descarga la imagen una vez y pulsa Actualizar.</p>
  <p>Usa un dispositivo virtual dedicado a juegos. Si no arranca, revisa la virtualización de la PC.</p></>:report&&<>
  <label className="field">Perfil de Android<select value={name} disabled={busy} onChange={e=>{choose(e.target.value);say('')}}>{report.avds.map(n=><option key={n}>{n}</option>)}</select></label>
  <div className="bindings"><button className="secondary" disabled={busy||!name} onClick={()=>act('boot')}>Iniciar Android</button><span>{memory} MB de RAM · GPU automática</span></div>
  </>}
  </section>
  <section className="card"><div className="card-title"><h2>Juegos importados</h2><button className="quiet" disabled={busy} onClick={usb}>Biblioteca USB</button></div>
  {game?<><label className="field">Copia local<select disabled={busy} value={tag} onChange={e=>{pick(e.target.value);say('')}}>{report?.games.map(g=><option key={g.tag} value={g.tag}>{g.id} · {new Date(Number(g.tag.split('-').pop())).toLocaleString('es-PE')}</option>)}</select></label>
  <p>{game.count} APK · {game.saves} carpetas de partidas. Si el juego ya está instalado, se abrirá la versión existente.</p>
  <div className="bindings"><button className="primary" disabled={busy||!name} onClick={()=>act('play')}><Play size={16}/> {game.count?'Instalar o jugar':'Abrir juego instalado'}</button>
  {game.saves>0&&<button className="secondary" disabled={busy||!name} onClick={()=>act('restore')}>Restaurar sin sobrescribir</button>}</div>
  {game.saves>0&&<p>Para restaurar, cierra el juego desde Ajustes de Android virtual. Se omiten carpetas existentes, incluso vacías.</p>}</>:<p>Usa Biblioteca USB para importar una aplicación y sus partidas.</p>}
  </section>
  <div role="status" aria-live="polite" className={message?'notice':''}>{message}</div>
  <small>Instala solo copias de confianza. Algunos juegos requieren otra arquitectura, servicios de Google, licencia o conexión.</small>
  </>}
 </div>
}
