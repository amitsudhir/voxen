use std::{path::{Path,PathBuf},fs,io};
pub fn install(dir:&Path,lang:&str,source:&Path,vad:&Path)->Result<(),String>{
 if !["en","hi"].contains(&lang){return Err("Unsupported language".into())}
 fs::create_dir_all(dir).map_err(|e|e.to_string())?;
 let temp=dir.join(format!("{lang}.tmp"));let vad_temp=dir.join("vad.tmp");
 let result=(||->Result<(),String>{
 let input=fs::File::open(source).map_err(|e|e.to_string())?;
 let mut output=fs::File::create(&temp).map_err(|e|e.to_string())?;
 if source.extension().is_some_and(|e|e=="gz"){io::copy(&mut flate2::read::GzDecoder::new(input),&mut output)}else{io::copy(&mut &input,&mut output)}.map_err(|e|e.to_string())?;drop(output);
 fs::copy(vad,&vad_temp).map_err(|e|e.to_string())?;
 let model=tinyasr::Models::load_file(&temp,&vad_temp).map_err(str::to_string)?;
 if !model.langs().contains(&lang){return Err("Model language does not match".into())}drop(model);
 fs::copy(&temp,dir.join(format!("{lang}.tzf"))).map_err(|e|e.to_string())?;
 fs::copy(&vad_temp,dir.join("silero_vad.onnx")).map_err(|e|e.to_string())?;Ok(())})();
 let _=fs::remove_file(temp);let _=fs::remove_file(vad_temp);result
}
pub fn transcribe(dir:PathBuf,lang:String,pcm:Vec<f32>)->Result<String,String>{
 if !["en","hi"].contains(&lang.as_str()){return Err("Unsupported language".into())}
 if pcm.is_empty(){return Ok(String::new())}
 let mut models=tinyasr::Models::load_file(dir.join(format!("{lang}.tzf")),dir.join("silero_vad.onnx")).map_err(str::to_string)?;
 models.set_threads(2);
 let mut session=tinyasr::Session::new(&models,&lang,Default::default())?;
 let mut text=String::new();
 let mut append=|words:Vec<tinyasr::Word>,replace:bool|{if replace{text.clear()}for w in words{if !text.is_empty()&&!w.join{text.push(' ')}text.push_str(&w.text)}};
 for chunk in pcm.chunks(1600){for e in session.push(chunk){match e{tinyasr::Event::Commit(w)=>append(w,false),tinyasr::Event::Replace(w)=>append(w,true),_=>{}}}}
 for e in session.finish(){match e{tinyasr::Event::Commit(w)=>append(w,false),tinyasr::Event::Replace(w)=>append(w,true),_=>{}}}Ok(text)
}
