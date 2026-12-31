use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::sync::{Arc,Mutex,mpsc};
use std::thread;
pub struct Capture { pub level: Arc<std::sync::atomic::AtomicU32>, pub stop: mpsc::Sender<()>, pub result: mpsc::Receiver<Result<Vec<f32>,String>> }
pub fn start(index: Option<usize>) -> Result<Capture,String> {
 let level=Arc::new(std::sync::atomic::AtomicU32::new(0));let meter=level.clone();let (stop,rx)=mpsc::channel(); let (ready,wait)=mpsc::sync_channel(1); let (done,result)=mpsc::channel();
 thread::spawn(move || {
  let outcome=(|| -> Result<Vec<f32>,String> {
   let host=cpal::default_host();
   let device=match index {Some(i)=>host.input_devices().map_err(|e|e.to_string())?.nth(i),None=>host.default_input_device()}.ok_or("No microphone found")?;
   let supported=device.default_input_config().map_err(|e|e.to_string())?;
   let rate=supported.sample_rate().0; let channels=supported.channels() as usize; let config=supported.config();
   let data=Arc::new(Mutex::new(Vec::<f32>::new())); let errors=Arc::new(Mutex::new(None::<String>));
   let err=errors.clone(); let on_error=move |e:cpal::StreamError| {if let Ok(mut v)=err.lock(){*v=Some(e.to_string());}};
   let limit=rate as usize*120;
   macro_rules! input {($ty:ty,$convert:expr)=>{{let out=data.clone();let meter=meter.clone();device.build_input_stream(&config,move |samples:&[$ty],_|{let peak=samples.iter().map(|s|($convert)(*s).abs()).fold(0.0f32,f32::max);meter.store(peak.to_bits(),std::sync::atomic::Ordering::Relaxed);if let Ok(mut v)=out.lock(){for frame in samples.chunks_exact(channels){if v.len()>=limit{break}v.push(frame.iter().map(|s|($convert)(*s)).sum::<f32>()/channels as f32);}}},on_error,None)}}}
   let stream=match supported.sample_format(){cpal::SampleFormat::F32=>input!(f32,|x:f32|x),cpal::SampleFormat::I16=>input!(i16,|x:i16|x as f32/32768.0),cpal::SampleFormat::U16=>input!(u16,|x:u16|(x as f32-32768.0)/32768.0),_=>return Err("Unsupported microphone format".into())}.map_err(|e|e.to_string())?;
   stream.play().map_err(|e|e.to_string())?; let _=ready.send(Ok(())); let _=rx.recv_timeout(std::time::Duration::from_secs(120)); drop(stream);
   if let Some(e)=errors.lock().map_err(|e|e.to_string())?.take(){return Err(e)}
   let samples=data.lock().map_err(|e|e.to_string())?; Ok(resample(&samples,rate))
  })();
  if let Err(ref e)=outcome {let _=ready.try_send(Err(e.clone()));} let _=done.send(outcome);
 });
 wait.recv().map_err(|e|e.to_string())??; Ok(Capture{stop,result,level})
}
pub fn resample(input:&[f32],rate:u32)->Vec<f32>{
 if rate==0||input.is_empty(){return vec![]} if rate==16000{return input.to_vec()}
 let ratio=rate as f64/16000.0; let count=(input.len() as f64/ratio).floor() as usize;
 (0..count).map(|i|{let a=i as f64*ratio;let b=(i+1) as f64*ratio; if ratio>=1.0 {let mut sum=0.0;for j in a.floor() as usize..(b.ceil() as usize).min(input.len()){let weight=(b.min(j as f64+1.0)-a.max(j as f64)).max(0.0);sum+=input[j] as f64*weight;} (sum/ratio) as f32} else {let j=a.floor() as usize;let f=(a-j as f64) as f32;input[j]*(1.0-f)+input[(j+1).min(input.len()-1)]*f}}).collect()
}
#[cfg(test)] mod tests {use super::*;#[test]fn downsample(){assert_eq!(resample(&vec![0.5;48000],48000),vec![0.5;16000]);}#[test]fn empty(){assert!(resample(&[],48000).is_empty());}}
