pub const LANGUAGES: &[(&str,&str)] = &[
    ("en", "en-ru-uk"),
    ("ru", "en-ru-uk"),
    ("uk", "en-ru-uk"),
    ("es", "en-es-it-pt"),
    ("it", "en-es-it-pt"),
    ("pt", "en-es-it-pt"),
    ("uz-Latn", "uz"),
    ("uz-Latin-Russian", "uz"),
    ("uz-Cyrl", "uz"),
    ("fa", "fa"),
    ("km", "en-km"),
    ("ar", "ar"),
    ("ar-EG", "ar"),
    ("ar-Levantine", "ar"),
    ("ar-Gulf", "ar"),
    ("ar-IQ", "ar"),
    ("ar-MA", "ar"),
    ("ar-DZ", "ar"),
    ("ar-TN", "ar"),
    ("ar-LY", "ar"),
    ("ar-SD", "ar"),
    ("ar-YE", "ar"),
    ("ar-MR", "ar"),
    ("id", "id-ms"),
    ("ms", "id-ms"),
    ("fr", "fr-de"),
    ("de", "fr-de"),
    ("zh-Hans", "zh"),
    ("zh-Hant", "zh"),
    ("tr", "tr-az"),
    ("az", "tr-az"),
    ("hi", "hi-mr-ur"),
    ("hi-Deva", "hi-mr-ur"),
    ("mr", "hi-mr-ur"),
    ("mr-Deva", "hi-mr-ur"),
    ("ur", "hi-mr-ur"),
    ("pl", "pl-cs-sk"),
    ("cs", "pl-cs-sk"),
    ("sk", "pl-cs-sk"),
    ("bg", "bg-sr-hr-bs-sl-mk"),
    ("sr", "bg-sr-hr-bs-sl-mk"),
    ("sr_latn", "bg-sr-hr-bs-sl-mk"),
    ("hr", "bg-sr-hr-bs-sl-mk"),
    ("bs", "bg-sr-hr-bs-sl-mk"),
    ("sl", "bg-sr-hr-bs-sl-mk"),
    ("mk", "bg-sr-hr-bs-sl-mk"),
    ("ko", "ko"),
    ("vi", "vi"),
    ("nl", "nl-sv-no-da-is-af"),
    ("sv", "nl-sv-no-da-is-af"),
    ("no-Bokmål", "nl-sv-no-da-is-af"),
    ("no-Nynorsk", "nl-sv-no-da-is-af"),
    ("da", "nl-sv-no-da-is-af"),
    ("is", "nl-sv-no-da-is-af"),
    ("af", "nl-sv-no-da-is-af"),
    ("ja", "ja"),
    ("ja-Hira", "ja"),
    ("ja-Kana", "ja"),
    ("he", "he"),
    ("kk", "kk-ky"),
    ("ky", "kk-ky"),
    ("th", "th-lo"),
    ("lo", "th-lo"),
    ("my", "my"),
    ("gu", "gu-bn-pa-si-or-as"),
    ("bn", "bn"),
    ("pa", "gu-bn-pa-si-or-as"),
    ("si", "gu-bn-pa-si-or-as"),
    ("or", "gu-bn-pa-si-or-as"),
    ("as", "gu-bn-pa-si-or-as"),
    ("ta", "ta-te-kn-ml"),
    ("te", "ta-te-kn-ml"),
    ("kn", "ta-te-kn-ml"),
    ("ml", "ta-te-kn-ml"),
    ("hu", "hu-fi-et"),
    ("fi", "hu-fi-et"),
    ("et", "hu-fi-et"),
    ("ro", "ro-sq"),
    ("sq", "ro-sq"),
    ("el", "el"),
    ("ka", "ka-hy"),
    ("hy", "ka-hy"),
    ("yue", "yue"),
    ("lt", "lt-lv"),
    ("lv", "lt-lv"),
    ("ku-Kurmanji", "ku"),
    ("ku-Sorani", "ku"),
    ("tt", "tt-ba"),
    ("ba", "tt-ba"),
    ("mn", "mn"),
    ("tg", "tg"),
    ("tk", "tk"),
    ("am", "am"),
    ("be", "be"),
];
pub fn supported(lang:&str)->bool{LANGUAGES.iter().any(|(l,_)|*l==lang)}
pub fn bundle(lang:&str)->Option<&'static str>{LANGUAGES.iter().find(|(l,_)|*l==lang).map(|(_,f)|*f)}
use std::{path::{Path,PathBuf},fs,io};
pub fn install(dir:&Path,lang:&str,source:&Path,vad:&Path)->Result<(),String>{
 if !supported(lang){return Err("Unsupported language".into())}
 fs::create_dir_all(dir).map_err(|e|e.to_string())?;
 let temp=dir.join(format!("{lang}.tmp"));let vad_temp=dir.join("vad.tmp");
 let result=(||->Result<(),String>{
 let input=fs::File::open(source).map_err(|e|e.to_string())?;
 let mut output=fs::File::create(&temp).map_err(|e|e.to_string())?;
 if source.extension().is_some_and(|e|e=="gz"){io::copy(&mut flate2::read::GzDecoder::new(input),&mut output)}else{io::copy(&mut &input,&mut output)}.map_err(|e|e.to_string())?;drop(output);
 let input=fs::File::open(vad).map_err(|e|e.to_string())?; let mut output=fs::File::create(&vad_temp).map_err(|e|e.to_string())?; if vad.extension().is_some_and(|e|e=="gz"){io::copy(&mut flate2::read::GzDecoder::new(input),&mut output)}else{io::copy(&mut &input,&mut output)}.map_err(|e|e.to_string())?; drop(output);
 let model=tinyasr::Models::load_file(&temp,&vad_temp).map_err(str::to_string)?;
 if !model.langs().contains(&lang){return Err("Model language does not match".into())}drop(model);
 fs::copy(&temp,dir.join(format!("{lang}.tzf"))).map_err(|e|e.to_string())?;
 fs::copy(&vad_temp,dir.join("silero_vad.onnx")).map_err(|e|e.to_string())?;Ok(())})();
 let _=fs::remove_file(temp);let _=fs::remove_file(vad_temp);result
}
pub fn transcribe(dir:PathBuf,lang:String,pcm:Vec<f32>)->Result<String,String>{
 if !supported(&lang){return Err("Unsupported language".into())}
 if pcm.is_empty(){return Ok(String::new())}
 let mut models=tinyasr::Models::load_file(dir.join(format!("{lang}.tzf")),dir.join("silero_vad.onnx")).map_err(str::to_string)?;
 models.set_threads(2);
 let mut session=tinyasr::Session::new(&models,&lang,Default::default())?;
 let mut text=String::new();
 let mut append=|words:Vec<tinyasr::Word>,replace:bool|{if replace{text.clear()}for w in words{if !text.is_empty()&&!w.join{text.push(' ')}text.push_str(&w.text)}};
 for chunk in pcm.chunks(1600){for e in session.push(chunk){match e{tinyasr::Event::Commit(w)=>append(w,false),tinyasr::Event::Replace(w)=>append(w,true),_=>{}}}}
 for e in session.finish(){match e{tinyasr::Event::Commit(w)=>append(w,false),tinyasr::Event::Replace(w)=>append(w,true),_=>{}}}Ok(text)
}
