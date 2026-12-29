import { invoke } from '@tauri-apps/api/core';

export type Device = { serial: string; state: string; model: string; transport: string };
export type Engine = { adb:boolean; scrcpy:boolean; detail:string };
export type Session = { running:boolean; serial:string|null; lastExit:string|null };
export type Options = import("./Games").Profile & { serial:string; maxSize:number; fps:number; audio:boolean; control:boolean };
export const emptySession:Session={ running:false, serial:null, lastExit:null };
export const native = Boolean((window as Window & {__TAURI_INTERNALS__?:unknown}).__TAURI_INTERNALS__);
export const demoDevices: Device[] = [
  {serial:'DEMO-PIXEL-01',state:'device',model:'Pixel 8 (ejemplo)',transport:'USB'},
  {serial:'DEMO-ANDROID-02',state:'unauthorized',model:'Android (ejemplo)',transport:'USB'}
];
export const demoEngine:Engine={adb:true,scrcpy:true,detail:'Motor simulado; no se conecta a un teléfono.'};
export const labels: Record<string,string>={device:'Autorizado',unauthorized:'Autorizar en el celular',offline:'Sin respuesta','no-permissions':'Sin permisos',recovery:'Recovery',bootloader:'Bootloader',sideload:'Sideload'};
export const commands={
  engine:()=>invoke<Engine>('engine_status'),
  scan:()=>invoke<Device[]>('scan_devices'),
  session:()=>invoke<Session>('mirror_status'),
  start:(options:Options)=>invoke<Session>('start_mirror',{options}),
  stop:()=>invoke<Session>('stop_mirror'),
};
