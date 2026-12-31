import React,{useState} from 'react';
import {createRoot} from 'react-dom/client';
import {invoke} from '@tauri-apps/api/core';
import './style.css';
function App(){
 const [devices,setDevices]=useState<string[]>([]);
 const [error,setError]=useState('');
 const [busy,setBusy]=useState(false);
 const [checked,setChecked]=useState(false);
 async function scan(){setBusy(true);setError('');try{setDevices(await invoke<string[]>('microphones'));setChecked(true)}catch(e){setError(String(e))}finally{setBusy(false)}}
 return <main><header><strong>voxen<span>.</span></strong><small>Development preview</small></header><section><p className="eyebrow">ON-DEVICE DICTATION</p><h1>Your voice.<br/>Anywhere.</h1><p>Native Windows voice typing is under development. Speech recognition is not connected yet.</p></section><article><h2>Microphones</h2><p>Check which input devices Voxen can access.</p><button disabled={busy} onClick={scan}>{busy?'Checking…':'Detect microphones'}</button>{error&&<p role="alert">{error}</p>}{checked&&<ul>{devices.length?devices.map((d,i)=><li key={i}>{d}</li>):<li>No input devices found.</li>}</ul>}</article><footer>Voxen · Local-first desktop application</footer></main>
}
createRoot(document.getElementById('root')!).render(<App/>);