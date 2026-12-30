import {Virtual} from './Virtual';import {MonitorPlay} from 'lucide-react';
import {Library,usePC} from './Library';import {FolderDown} from 'lucide-react';
import {Games,initial,names,modes} from './Games';import {Gamepad2} from 'lucide-react';
import { useEffect, useRef, useState } from 'react';
import { MonitorSmartphone, Smartphone, Usb, Radio, RefreshCw, CircleCheck, CircleAlert, ChevronRight, Play, Square, Settings2, Volume2, MousePointer2, ShieldCheck, Cable, Terminal, X, Check, Monitor, Info, Laptop, HelpCircle } from 'lucide-react';
import { commands, demoDevices, demoEngine, emptySession, labels, native, type Device, type Engine, type Session } from './bridge';
import './App.css';
const defaultEngine:Engine={adb:false,scrcpy:false,detail:'Comprobando componentes locales…'};
const errorText=(e:unknown)=>typeof e==='string'?e:e instanceof Error?e.message:'No se pudo completar la operación.';

function App(){
  const [demo,setDemo]=useState(false);
  const [devices,setDevices]=useState<Device[]>([]);
  const [engine,setEngine]=useState<Engine>(native?defaultEngine:{adb:false,scrcpy:false,detail:'Abre AndroidLink en Windows para acceder a tu teléfono.'});
  const [selected,setSelected]=useState('');
  const [session,setSession]=useState<Session>(emptySession);
  const [busy,setBusy]=useState(false);
  const [error,setError]=useState('');
  const [audio,setAudio]=useState(true);
  const [control,setControl]=useState(true);
  const [profile,configure]=useState(initial);
  const system=usePC(configure);
  const {maxSize,fps}=profile;
  const setMaxSize=(maxSize:number)=>configure({...profile,maxSize});
  const setFps=(fps:number)=>configure({...profile,fps});
  const [panel,setPanel]=useState<'virtual'|'library'|'games'|'connection'|'help'|'diagnostics'>('connection');
  const [lastScan,setLastScan]=useState('');
  const [scanDone,setScanDone]=useState(false);
  const generation=useRef(0);
  const initialScan=useRef(false);
  const mutation=useRef(0);
  const current=devices.find(d=>d.serial===selected);
  const canStart=Boolean(current?.state==='device'&&engine.adb&&engine.scrcpy&&!session.running&&!busy&&(native||demo));
  const apply=(results:Device[])=>{
    setDevices(results);
    setSelected(old=>results.some(d=>d.serial===old)?old:results.find(d=>d.state==='device')?.serial??results[0]?.serial??'');
    setLastScan(new Date().toLocaleTimeString('es-PE',{hour:'2-digit',minute:'2-digit'}));
    setScanDone(true);
  };
  async function scan(){
    if (busy) return;
    setBusy(true);setError('');
    const g=generation.current;
    try{
      if(demo){ await new Promise(r=>setTimeout(r,280));if(g===generation.current)apply(demoDevices.map(d=>({...d}))); }
      else if(native){const e=await commands.engine();if(g!==generation.current)return;setEngine(e);
        if(!e.adb){apply([]);setError(e.detail);}else{const d=await commands.scan();if(g===generation.current)apply(d);}}
      else{setError('La vista previa no tiene acceso USB. Abre el programa de Windows o activa la demostración.');}
    }catch(e){if(g===generation.current){setError(errorText(e));setDevices([]);setSelected('');}}
    finally{if(g===generation.current)setBusy(false);}
  }
  useEffect(()=>{
    if(!native||demo)return;
    let active=true;
    commands.engine().then(e=>{if(active)setEngine(e)}).catch(e=>{if(active)setError(errorText(e))});
    const tick=()=>{const seq=mutation.current;void commands.session().then(s=>{if(active&&seq===mutation.current)setSession(s)}).catch(e=>{if(active&&seq===mutation.current)setError(errorText(e))})};
    void tick(); const timer=window.setInterval(tick,1200);
    return()=>{active=false;window.clearInterval(timer)};
  },[demo]);
  useEffect(()=>{if(native&&!demo&&!initialScan.current){initialScan.current=true;void scan();}},[]); // scan once on native launch; intentional
  function toggleDemo(){
    if(session.running||busy)return;
    generation.current++;setError('');setDevices([]);setSelected('');setSession(emptySession);setLastScan('');setScanDone(false);
    const next=!demo;setDemo(next);
    if(next){setEngine(demoEngine);apply(demoDevices.map(d=>({...d})));}
    else if(native){setEngine(defaultEngine);void commands.engine().then(setEngine).catch(e=>setError(errorText(e)));}
    else setEngine({adb:false,scrcpy:false,detail:'Abre AndroidLink en Windows para acceder a tu teléfono.'});
  }
  async function start(){
    if(!canStart||!current)return;
    if(profile.wide&&!/^[a-zA-Z][a-zA-Z0-9_]*(\.[a-zA-Z][a-zA-Z0-9_]*)+$/.test(profile.pkg)){setError('Indica el paquete de la app en Juegos y monitor.');return}
    if((profile.wide||profile.mode!=='normal')&&!control){setError('Activa Teclado y ratón para el perfil de juego.');return}
    if(profile.mode==='tap'&&!profile.keys.length){setError('Asigna una tecla en Juegos y monitor.');return}mutation.current++;setBusy(true);setError('');
    try{
      const result=demo?{running:true,serial:current.serial,lastExit:null}:await commands.start({serial:current.serial,audio,control,...profile});
      mutation.current++;setSession(result);
    }catch(e){setError(errorText(e))}
    finally{setBusy(false)}
  }
  async function stop(){
    if(busy||!session.running)return;mutation.current++;setBusy(true);setError('');
    try{const result=demo?{...emptySession,lastExit:'Demostración finalizada'}:await commands.stop();mutation.current++;setSession(result);}
    catch(e){setError(errorText(e))}finally{setBusy(false)}
  }
  const title=session.running?(demo?'Simulación activa':'Pantalla iniciada'):current?.state==='device'?'Listo para iniciar':current?.state==='unauthorized'?'Autoriza tu computadora':'Conecta tu Android';
  const subtitle=session.running?(demo?'Demostración sin dispositivo físico.':'La pantalla se abre en una ventana independiente de scrcpy.'):current?.state==='device'?'Selecciona la calidad y abre la pantalla.':current?.state==='unauthorized'?'Desbloquea el teléfono y acepta la autorización USB.':'Utiliza un cable USB con transferencia de datos.';
  return <div className="app">
    <aside className="sidebar">
      <div className="brand"><div className="brand-mark"><MonitorSmartphone size={23} strokeWidth={2}/></div><div>AndroidLink<span>OFFLINE</span></div></div>
      <div className="nav"><div className="nav-label">ESPACIO DE TRABAJO</div>
        <button className={panel==='connection'?'navitem active':'navitem'} onClick={()=>setPanel('connection')}><MonitorSmartphone size={19}/> Conexión <ChevronRight className="nav-arrow" size={16}/></button>
        <button className={panel==='library'?'navitem active':'navitem'} onClick={()=>setPanel('library')}><FolderDown size={19}/> Biblioteca USB</button>
        <button className={panel==='virtual'?'navitem active':'navitem'} onClick={()=>setPanel('virtual')}><MonitorPlay size={19}/> Android virtual</button>
        <button className={panel==='games'?'navitem active':'navitem'} onClick={()=>setPanel('games')}><Gamepad2 size={19}/> Juegos y monitor</button>
        <button className={panel==='diagnostics'?'navitem active':'navitem'} onClick={()=>setPanel('diagnostics')}><Terminal size={19}/> Diagnóstico <ChevronRight className="nav-arrow" size={16}/></button>
        <button className={panel==='help'?'navitem active':'navitem'} onClick={()=>setPanel('help')}><HelpCircle size={19}/> Guía de conexión <ChevronRight className="nav-arrow" size={16}/></button>
      </div>
      <div className="sidebottom"><div className="local"><ShieldCheck size={18}/><div><strong>Privacidad local</strong><small>Sin nube ni cuenta</small></div></div><div className="version">Windows x64 <span>2.0 · Fase 2</span></div></div>
    </aside>
    <main>
      <header className="topbar"><div className="crumb">AndroidLink <ChevronRight size={14}/> <span>{panel==='connection'?'Conexión':panel==='games'?'Juegos y monitor':panel==='virtual'?'Android virtual':panel==='library'?'Biblioteca USB':panel==='help'?'Guía de conexión':'Diagnóstico'}</span></div><div className="top-actions"><span className={'offline-badge '+(demo?'demo-label':'')}><i/>{demo?'Modo demostración':native?'Modo local':'Vista previa'}</span><button className="quiet" onClick={toggleDemo} disabled={session.running||busy}>{demo?'Salir de demo':'Probar demo'}</button></div></header>
      <div className="content">
        {demo&&<div className="notice demo"><Info size={18}/><span><strong>Demostración:</strong> los teléfonos y la sesión son simulados. No se envían órdenes a ningún equipo.</span></div>}
        {error&&<div role="alert" className="notice error"><CircleAlert size={18}/><span>{error}</span><button aria-label="Cerrar aviso" onClick={()=>setError('')}><X size={16}/></button></div>}
        <Virtual active={panel==='virtual'} enabled={native&&!demo} ram={system.pc?.ram||0} usb={()=>setPanel('library')}/>
        <div hidden={panel!=='library'}><Library key={String(demo)+selected} device={current} system={system} demo={demo} locked={busy||session.running} back={()=>setPanel('connection')}/></div>
        {panel==='games'&&<Games p={profile} set={configure} back={()=>setPanel('connection')} locked={busy||session.running}/>}
        {panel==='connection'&&<>
          <div className="page-head"><div><h1>Tu Android en tu PC</h1><p>Conecta, visualiza y controla tu dispositivo.</p></div><button className="secondary" onClick={scan} disabled={busy||(!native&&!demo)}><RefreshCw size={17} className={busy?'spin':''}/>{busy?'Procesando…':'Buscar dispositivos'}</button></div>
          <div className="workspace">
            <section className="stage">
              <div className="sectionbar"><div><Monitor size={17}/><strong>Pantalla del dispositivo</strong></div><span className={'state '+(session.running?'good':'')}><i/>{session.running?(demo?'Simulada':'Proceso activo'):'En espera'}</span></div>
              <div className="stage-inner">
                <div className="orbit">
                  <div className={'phone '+(session.running?'on':'')}><div className="phone-camera"/><div className="phone-body">{session.running&&demo?<div className="mock-screen"><span>10:24</span><small>Pantalla de ejemplo</small><div className="mock-apps">{['Photos','Maps','Files','Music'].map((a,i)=><div key={a}><i className={'mock-icon c'+i}/><small>{a}</small></div>)}</div><div className="mock-home"/></div>:<><div className="phone-symbol">{session.running?<MonitorSmartphone size={39}/>:<Smartphone size={36}/>}</div><div className="phone-line"/><div className="phone-line short"/></>}</div></div>
                  <div className="connector"><Usb size={18}/></div>
                </div>
                <div className="stage-copy"><h2>{title}</h2><p>{subtitle}</p></div>
                {session.running?<button className="danger" onClick={stop} disabled={busy}><Square size={17}/> Cerrar sesión</button>:<button className="primary" disabled={!canStart} onClick={start}><Play size={17} fill="currentColor"/> Abrir pantalla</button>}
                {!native&&!demo&&<small>Usa Probar demo para explorar la interfaz.</small>}
                {session.lastExit&&!session.running&&<div className="session-message">{session.lastExit}</div>}
              </div>
              <button className="quiet" onClick={()=>setPanel('games')}><Gamepad2 size={17}/>{names[modes.indexOf(profile.mode)]} · {profile.view==='full'?'Pantalla completa':profile.view==='auto'?'Ventana automática':profile.view+' px'}</button><div className="stage-foot"><span><Cable size={15}/> USB</span><span><ShieldCheck size={15}/> Sin servidores externos</span><span>{demo?'Simulación':session.running?'Ventana independiente':'Sin captura'}</span></div>
            </section>
            <div className="rightcol">
              <section className="card devices">
                <div className="card-title"><h2>Dispositivos</h2><span className="count">{devices.length}</span></div>
                {devices.length? <div className="device-list">{devices.map(d=><button key={d.serial} className={'device-row '+(selected===d.serial?'selected':'')} onClick={()=>setSelected(d.serial)} disabled={session.running||busy}><div className="device-icon"><Smartphone size={20}/></div><div className="device-name"><strong>{d.model}</strong><small>{labels[d.state]??d.state} · {d.transport}</small></div>{selected===d.serial?<Check size={18} className="mint"/>:<ChevronRight size={16}/>}</button>)}</div>:<div className="empty-device"><Usb size={23}/><div><strong>{scanDone?'No se encontraron dispositivos':'Ningún dispositivo'}</strong><small>{scanDone?'Verifica el cable y la depuración USB.':'Busca tu Android para comenzar.'}</small></div></div>}
                <div className="device-foot"><span>{lastScan?'Último escaneo: '+lastScan:'Aún sin escaneo'}</span><button onClick={()=>setPanel('help')}>Ayuda <ChevronRight size={13}/></button></div>
              </section>
              <section className="card quality">
                <div className="card-title"><h2>Configuración de pantalla</h2><Settings2 size={18}/></div>
                <label className="field">Lado mayor del video<select value={maxSize} onChange={e=>setMaxSize(Number(e.target.value))} disabled={session.running||busy}><option value={720}>720 px · Ligera</option><option value={1080}>1080 px · Equilibrada</option><option value={1440}>1440 px · Alta</option><option value={0}>Original</option></select></label>
                <div className="field">Fotogramas por segundo<div className="segmented" style={{display:"grid",gridTemplateColumns:"1fr 1fr"}}>{[30,60,90,120].map(n=><button key={n} aria-pressed={fps===n} className={fps===n?'chosen':''} disabled={session.running||busy} onClick={()=>setFps(n)}>{n} FPS</button>)}</div></div>
                <label className="switch-row"><Volume2 size={18}/><span><strong>Audio</strong><small>Android 11 o superior</small></span><input type="checkbox" checked={audio} onChange={e=>setAudio(e.target.checked)} disabled={session.running||busy}/></label>
                <label className="switch-row"><MousePointer2 size={18}/><span><strong>Teclado y ratón</strong><small>Control interactivo</small></span><input type="checkbox" checked={control} onChange={e=>setControl(e.target.checked)} disabled={session.running||busy}/></label>
              </section>
            </div>
          </div>
          <section className="enginebar"><div className="indicator-icon"><Terminal size={21}/></div><div><strong>Motor de conexión</strong><small>{engine.detail}</small></div><div className="engine-pills"><span className={engine.adb?'ok':'pending'}>{engine.adb?<CircleCheck size={15}/>:<CircleAlert size={15}/>} ADB</span><span className={engine.scrcpy?'ok':'pending'}>{engine.scrcpy?<CircleCheck size={15}/>:<CircleAlert size={15}/>} scrcpy</span></div><button className="quiet" onClick={()=>setPanel('diagnostics')}>Ver detalles <ChevronRight size={15}/></button></section>
        </>}
        {panel==='help'&&<><div className="page-head"><div><h1>Guía de conexión</h1><p>Vincula tu teléfono de manera segura por USB.</p></div><button className="secondary" onClick={()=>setPanel('connection')}>Volver a conexión</button></div>
          <div className="help-grid">{[{icon:Smartphone,title:'Activa las opciones de desarrollador',text:'En Ajustes > Acerca del teléfono, toca Número de compilación siete veces. El nombre puede variar según la marca.'},{icon:Usb,title:'Activa la depuración USB',text:'En Opciones de desarrollador, activa Depuración USB. Conecta un cable que permita datos, no solo carga.'},{icon:ShieldCheck,title:'Autoriza la PC',text:'Desbloquea el móvil y acepta la petición de depuración USB únicamente si confías en esta computadora.'},{icon:Laptop,title:'Abre AndroidLink',text:'Busca dispositivos. Selecciona tu teléfono autorizado, ajusta la calidad y pulsa Abrir pantalla.'}].map((s,i)=><article className="card help-card" key={s.title}><div className="help-icon"><s.icon size={27}/></div><span>Paso {i+1}</span><h2>{s.title}</h2><p>{s.text}</p></article>)}</div>
          <section className="card troubleshooting"><h2>Si el teléfono no aparece</h2><ul><li>Cambia el puerto USB o usa otro cable de datos.</li><li>Comprueba que Windows reconozca el dispositivo y, si hace falta, instala el controlador del fabricante.</li><li>Si aparece como no autorizado, acepta la solicitud en el teléfono.</li><li>Al terminar, desactiva la depuración USB cuando ya no la necesites.</li></ul></section></>}
        {panel==='diagnostics'&&<><div className="page-head"><div><h1>Diagnóstico</h1><p>Estado del motor, los dispositivos y la sesión local.</p></div><button className="secondary" disabled={busy||(!native&&!demo)} onClick={scan}><RefreshCw size={17}/> Actualizar</button></div>
          <div className="diagnostic-grid">{[{label:'ADB',status:engine.adb,desc:'Detección de dispositivos'},{label:'scrcpy',status:engine.scrcpy,desc:'Motor de pantalla'},{label:'Dispositivos',status:devices.some(d=>d.state==='device'),desc:devices.length+' detectados'},{label:'Sesión',status:session.running,desc:session.running?'Proceso activo':'Inactiva'}].map(d=><article className="card diag" key={d.label}><span>{d.label}</span>{d.status?<CircleCheck className="mint" size={26}/>:<CircleAlert className="muted" size={26}/>}<strong>{d.status?'Disponible':'No activo'}</strong><small>{d.desc}</small></article>)}</div>
          <section className="card diagnostic-table"><h2>Dispositivos detectados</h2>{devices.length?<table><thead><tr><th>Modelo</th><th>Identificador</th><th>Estado</th><th>Transporte</th></tr></thead><tbody>{devices.map(d=><tr key={d.serial}><td>{d.model}</td><td>{d.serial}</td><td>{labels[d.state]??d.state}</td><td>{d.transport}</td></tr>)}</tbody></table>:<p>No hay resultados del escaneo. Conecta el dispositivo y actualiza.</p>}<div className="notice inline"><Radio size={18}/>{engine.detail}</div>{session.lastExit&&<p>Última sesión: {session.lastExit}</p>}</section></>}
      </div>
      <footer><span>AndroidLink Offline • Fase 2</span><span>Conexión USB · Motor scrcpy 5.2</span></footer>
    </main>
  </div>
}
export default App;

