import {useState} from 'react'
import {Gamepad2,Monitor,Keyboard,MousePointer2} from 'lucide-react'
type Key={code:number,x:number,y:number}
export type Profile={view:string,mode:string,keys:Key[],width:number,height:number,wide:string,pkg:string,rate:number,codec:string,maxSize:number,fps:number}
export const initial:Profile={view:'auto',mode:'normal',keys:[],width:0,height:0,wide:'',pkg:'',rate:8,codec:'h264',maxSize:1080,fps:30}
export const modes=['normal','keyboard','pad','tap','pc']
export const names=['Estándar','Teclado físico','Mando de PC','Teclas táctiles','Teclado + ratón']
const icons=[MousePointer2,Keyboard,Gamepad2,Monitor,Keyboard]
const tips=['Usa el ratón para tocar la pantalla del teléfono.','El juego debe admitir teclados externos. Configura las teclas dentro del juego.','Conecta un mando a la PC antes de iniciar. Requiere soporte de mando en Android y en el juego.','Cada tecla envía un toque breve con la ventana de scrcpy al frente. Puede haber latencia. No admite joystick continuo ni multitáctil.','Usa el teclado y el ratón físicos. Alt izquierdo libera el cursor. Configura movimiento, salto y cámara dentro del juego si admite esos controles.']
export function Games({p,set,back,locked}:{p:Profile,set:(p:Profile)=>void,back:()=>void,locked:boolean}){
 const [image,show]=useState(''),[code,pick]=useState(32),[msg,say]=useState('')
 const [slot,choose]=useState('1')
 const update=(v:Partial<Profile>)=>set({...p,...v})
 const label=(n:number)=>n===32?'Espacio':String.fromCharCode(n)
 return <><div className="page-head"><div><h1>Juegos y monitor</h1><p>Configura los controles antes de abrir la pantalla.</p></div><button className="secondary" onClick={back}>Volver al dispositivo</button></div>
 {locked&&<div className="notice">Cierra la sesión para cambiar el perfil.</div>}
 <fieldset disabled={locked} className="gaming">
 <div className="card"><div className="card-title"><h2>Perfil de juego</h2><select aria-label="Perfil" value={slot} onChange={e=>{choose(e.target.value);say('')}}>{[1,2,3,4,5].map(i=><option key={i} value={i}>Juego {i}</option>)}</select></div>
 <div className="modes">{modes.map((m,i)=>{const Icon=icons[i];return <button key={m} aria-pressed={p.mode===m} onClick={()=>update({mode:m,...(m==='tap'?{wide:''}:{})})}><Icon size={21}/>{names[i]}</button>})}</div>
 <p>{tips[modes.indexOf(p.mode)]}</p>
 <label className="field">Vista en el monitor · {screen.width} × {screen.height} px lógicos<select value={p.view} onChange={e=>update({view:e.target.value})}><option value="auto">Ventana automática</option><option value="full">Pantalla completa · conservar proporción</option>{[720,900,1080].map(n=><option key={n} value={n}>Ventana de {n} px de alto</option>)}</select></label>
 <div className="bindings">
 <button className="secondary" onClick={()=>update({mode:'pc',view:'full',wide:'1920x1080',pkg:'com.mojang.minecraftpe',maxSize:0,rate:20,fps:60,codec:'h264'})}>Minecraft para Android</button>
 <button className="secondary" onClick={()=>update({mode:'normal',wide:'1920x1080',pkg:'',view:'full',maxSize:0,rate:16,fps:60,codec:'h264'})}>Otra app horizontal</button>
 <button className="quiet" onClick={()=>update({wide:'',view:'full'})}>Duplicar el teléfono</button></div>
 <label className="field">Pantalla de Android<select disabled={p.mode==='tap'} value={p.wide} onChange={e=>update({wide:e.target.value,maxSize:0})}><option value="">Pantalla del teléfono</option>{['1280x720','1920x1080','2560x1440'].map(n=><option key={n} value={n}>Horizontal · {n}</option>)}</select></label>
 {p.wide?<><label className="field">Paquete de la app instalada<input style={{padding:10,borderRadius:8}} placeholder="com.ejemplo.juego" value={p.pkg} onChange={e=>update({pkg:e.target.value.trim()})}/></label><p>Si la app queda en vertical, en negro o no recibe el ratón, vuelve a duplicar el teléfono y gira el dispositivo.</p></>:<p>Gira el teléfono para jugar en horizontal. El mapa táctil usa la pantalla original.</p>}
 <label className="field">Video<select value={p.codec} onChange={e=>update({codec:e.target.value})}><option value="h264">H.264 · Compatible</option><option value="h265">H.265 · Requiere soporte del teléfono y PC</option></select></label>
 <label className="field">Tasa de video<select value={p.rate} onChange={e=>update({rate:Number(e.target.value)})}>{[8,12,16,20,32].map(n=><option key={n} value={n}>{n} Mbps</option>)}</select></label>
 <label className="field">Límite de fotogramas<select value={p.fps} onChange={e=>update({fps:Number(e.target.value)})}>{[30,60,90,120].map(n=><option key={n} value={n}>{n} FPS</option>)}</select></label>
 <p>El rendimiento depende del juego, el teléfono y el monitor. Si hay retrasos, prueba 1280 × 720 y 60 FPS.</p></div>
 {p.mode==='tap'&&<div className="card"><h2>Mapa táctil · {p.keys.length}/24</h2><p>Carga una captura original del teléfono, sin recortarla. Elige una tecla y haz clic en el botón del juego. Mantén la misma orientación y resolución al jugar.</p>
 <input aria-label="Captura del juego" type="file" accept="image/png,image/jpeg,image/webp" onChange={e=>{const file=e.target.files?.[0];if(!file)return;const r=new FileReader();r.onload=()=>{const img=new Image();img.onload=()=>{show(img.src);const width=img.naturalWidth,height=img.naturalHeight;update({width,height,keys:p.width===width&&p.height===height?p.keys:[]});say('Imagen local. Solo se guardan las coordenadas.')};img.onerror=()=>say('Imagen inválida');img.src=String(r.result)};r.readAsDataURL(file)}}/>
 <select aria-label="Tecla" value={code} onChange={e=>pick(+e.target.value)}>{Array.from(' WASDQERFZXCVBGTYUIOPHJKLNM0123456789').map(c=><option value={c.charCodeAt(0)} key={c}>{label(c.charCodeAt(0))}</option>)}</select>
 {image&&<div className="board" onClick={e=>{if(locked)return;const b=e.currentTarget.getBoundingClientRect(),keys=p.keys.filter(k=>k.code!==code);if(keys.length>=24)return;update({keys:[...keys,{code,x:Math.min(p.width-1,Math.floor((e.clientX-b.left)*p.width/b.width)),y:Math.min(p.height-1,Math.floor((e.clientY-b.top)*p.height/b.height))}]})}}><img src={image} alt="Referencia para asignar botones" draggable={false}/>{p.keys.map(k=><b key={k.code} style={{left:k.x/p.width*100+'%',top:k.y/p.height*100+'%'}}>{label(k.code)}</b>)}</div>}
 <div className="bindings">{p.keys.map(k=><button key={k.code} className="quiet" onClick={()=>update({keys:p.keys.filter(v=>v.code!==k.code)})}>{label(k.code)} · {k.x}, {k.y} ×</button>)}</div>
 <small>{p.width?p.width+' × '+p.height+' px · ':''}Usa la × para quitar una tecla. Al cambiar dimensiones se borra el mapa actual.</small></div>}
 <div className="bindings"><button className="primary" onClick={()=>{try{localStorage.setItem('game-'+slot,JSON.stringify(p));say('Perfil '+slot+' guardado en esta PC.')}catch{say('No se pudo guardar.')}}}>Guardar perfil</button><button className="secondary" onClick={()=>{try{const v=localStorage.getItem('game-'+slot);if(!v)return say('Perfil vacío');set({...initial,...JSON.parse(v)});show('');say('Perfil '+slot+' cargado.')}catch{say('Perfil no disponible.')}}}>Cargar perfil</button><button className="quiet" onClick={()=>{set(initial);show('');say('Configuración estándar aplicada.')}}>Restablecer</button><span role="status">{msg}</span></div></fieldset></>
}
