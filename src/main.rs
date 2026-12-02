use std::{collections::HashMap,env,fs,path::{Path,PathBuf},process::Command};

#[derive(Clone,Debug,PartialEq)]
enum T{W(String),N(f64),S(String),P(String),E}
#[derive(Clone,Debug)]
enum X{N(f64),S(String),B(bool),V(String),U(String,Box<X>),D(Box<X>,String,Box<X>),C(String,Vec<X>),A(Vec<X>)}
#[derive(Clone,Debug)]
enum St{L(String,X),F(String,Vec<String>,Vec<St>),R(Option<X>),I(X,Vec<St>,Vec<St>),W(X,Vec<St>),B(Vec<St>),X(X)}

fn lex(s:&str)->Result<Vec<T>,String>{
 let c:Vec<char>=s.chars().collect();let mut i=0;let mut v=vec![];
 while i<c.len(){let q=c[i];if q.is_whitespace()||q==';'{i+=1;continue}
 if q=='#'||(q=='/'&&c.get(i+1)==Some(&'/')){while i<c.len()&&c[i]!='\n'{i+=1}continue}
 if q.is_ascii_alphabetic()||q=='_'{let a=i;i+=1;while i<c.len()&&(c[i].is_ascii_alphanumeric()||c[i]=='_'){i+=1}v.push(T::W(c[a..i].iter().collect()));continue}
 if q.is_ascii_digit(){let a=i;i+=1;while i<c.len()&&(c[i].is_ascii_digit()||c[i]=='.'){i+=1}v.push(T::N(c[a..i].iter().collect::<String>().parse().map_err(|_|"Invalid number")?));continue}
 if q=='"'{i+=1;let mut z=String::new();let mut ok=false;while i<c.len(){if c[i]=='"'{i+=1;ok=true;break}if c[i]=='\\'&&i+1<c.len(){i+=1;z.push(match c[i]{'n'=>'\n','t'=>'\t',x=>x});i+=1}else{z.push(c[i]);i+=1}}if !ok{return Err("Unterminated string".into())}v.push(T::S(z));continue}
 let pair=if i+1<c.len(){format!("{}{}",q,c[i+1])}else{String::new()};if ["==","!=","<=",">=","&&","||"].contains(&pair.as_str()){v.push(T::P(pair));i+=2;continue}
 if "{}()[],:+-*/%=<>!".contains(q){v.push(T::P(q.to_string()));i+=1;continue}return Err(format!("Unexpected character '{}'",q))
 }v.push(T::E);Ok(v)
}
struct P{t:Vec<T>,i:usize}
impl P{
 fn new(t:Vec<T>)->Self{Self{t,i:0}}fn peek(&self)->&T{&self.t[self.i]}fn take(&mut self)->T{let x=self.t[self.i].clone();if x!=T::E{self.i+=1}x}
 fn eat(&mut self,s:&str)->bool{if self.peek()==&T::P(s.into()){self.take();true}else{false}}
 fn word(&mut self)->Result<String,String>{if let T::W(x)=self.take(){Ok(x)}else{Err("Expected identifier".into())}}
 fn block(&mut self)->Result<Vec<St>,String>{if !self.eat("{"){return Err("Expected '{'".into())}let mut b=vec![];while !self.eat("}"){if self.peek()==&T::E{return Err("Unclosed block".into())}b.push(self.stmt()?)}Ok(b)}
 fn all(&mut self)->Result<Vec<St>,String>{let mut b=vec![];while self.peek()!=&T::E{b.push(self.stmt()?)}Ok(b)}
 fn stmt(&mut self)->Result<St,String>{if let T::W(w)=self.peek().clone(){match w.as_str(){
 "let"|"const"=>{self.take();let n=self.word()?;if self.eat(":"){self.word()?;}if !self.eat("="){return Err("Expected '='".into())}return Ok(St::L(n,self.expr(0)?))}
 "fn"=>{self.take();let n=self.word()?;if !self.eat("("){return Err("Expected '('".into())}let mut a=vec![];if !self.eat(")"){loop{a.push(self.word()?);if self.eat(")"){break}if !self.eat(","){return Err("Expected ','".into())}}}return Ok(St::F(n,a,self.block()?))}
 "return"=>{self.take();if self.peek()==&T::E||self.peek()==&T::P("}".into()){return Ok(St::R(None))}return Ok(St::R(Some(self.expr(0)?)))}
 "if"=>{self.take();let c=self.expr(0)?;let a=self.block()?;let b=if self.peek()==&T::W("else".into()){self.take();self.block()?}else{vec![]};return Ok(St::I(c,a,b))}
 "while"=>{self.take();let c=self.expr(0)?;return Ok(St::W(c,self.block()?))}
 _=>()}}
 if self.peek()==&T::P("{".into()){return Ok(St::B(self.block()?))}Ok(St::X(self.expr(0)?))}
 fn prec(s:&str)->u8{match s{"||"=>1,"&&"=>2,"=="|"!="|"<"|">"|"<="|">="=>3,"+"|"-"=>4,"*"|"/"|"%"=>5,_=>0}}
 fn expr(&mut self,m:u8)->Result<X,String>{let mut a=match self.take(){
 T::N(n)=>X::N(n),T::S(s)=>X::S(s),T::W(s)if s=="true"=>X::B(true),T::W(s)if s=="false"=>X::B(false),
 T::W(s)=>if self.eat("("){let mut v=vec![];if !self.eat(")"){loop{v.push(self.expr(0)?);if self.eat(")"){break}if !self.eat(","){return Err("Expected ','".into())}}}X::C(s,v)}else{X::V(s)},
 T::P(s)if s=="-"||s=="!"=>X::U(s,Box::new(self.expr(6)?)),
 T::P(s)if s=="("=>{let x=self.expr(0)?;if !self.eat(")"){return Err("Expected ')'".into())}x},
 T::P(s)if s=="["=>{let mut v=vec![];if !self.eat("]"){loop{v.push(self.expr(0)?);if self.eat("]"){break}if !self.eat(","){return Err("Expected ','".into())}}}X::A(v)},
 _=>return Err("Expected expression".into())};
 loop{let op=if let T::P(s)=self.peek(){s.clone()}else{break};let p=Self::prec(&op);if p==0||p<m{break}self.take();a=X::D(Box::new(a),op,Box::new(self.expr(p+1)?))}Ok(a)}
}
#[derive(Clone,Debug,PartialEq)]enum V{N(f64),S(String),B(bool),A(Vec<V>),Z}
impl std::fmt::Display for V{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{match self{V::N(n)if n.fract()==0.=>write!(f,"{}",*n as i64),V::N(n)=>write!(f,"{}",n),V::S(s)=>write!(f,"{}",s),V::B(b)=>write!(f,"{}",b),V::A(a)=>write!(f,"[{}]",a.iter().map(|x|x.to_string()).collect::<Vec<_>>().join(", ")),V::Z=>write!(f,"null")}}}
impl V{fn truth(&self)->bool{match self{V::B(x)=>*x,V::N(x)=>*x!=0.,V::Z=>false,_=>true}}}
#[derive(Clone)]struct Fun{p:Vec<String>,b:Vec<St>}
struct Vm{s:Vec<HashMap<String,V>>,f:HashMap<String,Fun>,r:Option<V>}
impl Vm{
 fn new()->Self{Self{s:vec![HashMap::new()],f:HashMap::new(),r:None}}
 fn get(&self,n:&str)->Result<V,String>{for x in self.s.iter().rev(){if let Some(v)=x.get(n){return Ok(v.clone())}}Err(format!("Unknown variable '{}'",n))}
 fn ev(&mut self,x:&X)->Result<V,String>{match x{
 X::N(n)=>Ok(V::N(*n)),X::S(s)=>Ok(V::S(s.clone())),X::B(b)=>Ok(V::B(*b)),X::V(n)=>self.get(n),
 X::A(a)=>Ok(V::A(a.iter().map(|x|self.ev(x)).collect::<Result<_,_>>()?)),
 X::U(o,x)=>{let v=self.ev(x)?;match(o.as_str(),v){("-",V::N(n))=>Ok(V::N(-n)),("!",v)=>Ok(V::B(!v.truth())),_=>Err("Invalid unary operation".into())}},
 X::D(a,o,b)=>{let x=self.ev(a)?;if o=="&&"&&!x.truth(){return Ok(V::B(false))}if o=="||"&&x.truth(){return Ok(V::B(true))}let y=self.ev(b)?;match(x,o.as_str(),y){
 (V::N(a),"+",V::N(b))=>Ok(V::N(a+b)),(V::N(a),"-",V::N(b))=>Ok(V::N(a-b)),(V::N(a),"*",V::N(b))=>Ok(V::N(a*b)),(V::N(_),"/",V::N(b))if b==0.=>Err("Division by zero".into()),(V::N(a),"/",V::N(b))=>Ok(V::N(a/b)),(V::N(a),"%",V::N(b))=>Ok(V::N(a%b)),
 (V::S(a),"+",b)=>Ok(V::S(a+&b.to_string())),(V::N(a),"==",V::N(b))=>Ok(V::B(a==b)),(V::N(a),"!=",V::N(b))=>Ok(V::B(a!=b)),(V::N(a),"<",V::N(b))=>Ok(V::B(a<b)),(V::N(a),">",V::N(b))=>Ok(V::B(a>b)),(V::N(a),"<=",V::N(b))=>Ok(V::B(a<=b)),(V::N(a),">=",V::N(b))=>Ok(V::B(a>=b)),(a,"==",b)=>Ok(V::B(a==b)),(a,"!=",b)=>Ok(V::B(a!=b)),(a,"&&",b)=>Ok(V::B(a.truth()&&b.truth())),(a,"||",b)=>Ok(V::B(a.truth()||b.truth())),_=>Err(format!("Invalid operands for '{}'",o))}},
 X::C(n,a)=>{let v=a.iter().map(|x|self.ev(x)).collect::<Result<Vec<_>,_>>()?;self.call(n,v)}
 }}
 fn call(&mut self,n:&str,a:Vec<V>)->Result<V,String>{
  match n{
   "print"=>{println!("{}",a.first().unwrap_or(&V::Z));return Ok(V::Z)}
   "len"=>return match a.first(){Some(V::S(s))=>Ok(V::N(s.chars().count()as f64)),Some(V::A(v))=>Ok(V::N(v.len()as f64)),_=>Err("len expects string or array".into())},
   "input"=>{let mut s=String::new();std::io::stdin().read_line(&mut s).map_err(|e|e.to_string())?;return Ok(V::S(s.trim_end().into()))}
   "abs"|"sqrt"|"floor"|"ceil"|"round"=>return match a.as_slice(){
    [V::N(value)]=>{
     let result=match n{"abs"=>value.abs(),"sqrt"=>if *value>=0.0{value.sqrt()}else{return Err("sqrt expects a non-negative number".into())},"floor"=>value.floor(),"ceil"=>value.ceil(),"round"=>value.round(),_=>0.0};
     Ok(V::N(result))
    },
    _=>Err(format!("{} expects one number",n))
   },
   "min"|"max"=>return match a.as_slice(){[V::N(x),V::N(y)]=>Ok(V::N(if n=="min"{x.min(*y)}else{x.max(*y)})),_=>Err(format!("{} expects two numbers",n))},
   "str"=>return a.first().map(|x|V::S(x.to_string())).ok_or("str expects one value".into()),
   "number"=>return match a.first(){Some(V::N(x))=>Ok(V::N(*x)),Some(V::S(x))=>x.parse::<f64>().map(V::N).map_err(|_|"number could not convert the string".into()),_=>Err("number expects a number or string".into())},
   "type"=>return a.first().map(|x|V::S(match x{V::N(_)=>"number",V::S(_)=>"string",V::B(_)=>"boolean",V::A(_)=>"array",V::Z=>"null"}.into())).ok_or("type expects one value".into()),
   _=>()
  }
  let f=self.f.get(n).ok_or_else(||format!("Unknown function '{}'",n))?.clone();
  if f.p.len()!=a.len(){return Err(format!("{} expects {} arguments",n,f.p.len()))}
  self.s.push(HashMap::new());
  for(p,v)in f.p.into_iter().zip(a){self.s.last_mut().unwrap().insert(p,v);}
  self.r=None;
  self.block(&f.b)?;
  let v=self.r.take().unwrap_or(V::Z);
  self.s.pop();
  Ok(v)
 }
 fn st(&mut self,x:&St)->Result<(),String>{if self.r.is_some(){return Ok(())}match x{
 St::L(n,e)=>{let v=self.ev(e)?;self.s.last_mut().unwrap().insert(n.clone(),v);}
 St::F(n,p,b)=>{self.f.insert(n.clone(),Fun{p:p.clone(),b:b.clone()});}
 St::R(e)=>{self.r=Some(if let Some(e)=e{self.ev(e)?}else{V::Z});}
 St::X(e)=>{self.ev(e)?;}
 St::B(b)=>{self.s.push(HashMap::new());self.block(b)?;self.s.pop();}
 St::I(c,a,b)=>if self.ev(c)?.truth(){self.block(a)?}else{self.block(b)?},
 St::W(c,b)=>{let mut i=0;while self.ev(c)?.truth()&&self.r.is_none(){self.block(b)?;i+=1;if i>1_000_000{return Err("Loop iteration limit exceeded".into())}}}
 }Ok(())}
 fn block(&mut self,b:&[St])->Result<(),String>{for x in b{self.st(x)?;if self.r.is_some(){break}}Ok(())}
 fn run(&mut self,b:&[St])->Result<(),String>{self.block(b)?;if self.f.contains_key("main"){self.call("main",vec![])?;}Ok(())}
}
fn ce(x:&X)->String{match x{X::N(n)=>n.to_string(),X::S(s)=>format!("std::string({:?})",s),X::B(b)=>b.to_string(),X::V(n)=>n.clone(),X::U(o,x)=>format!("({}{})",o,ce(x)),X::D(a,o,b)=>format!("({} {} {})",ce(a),o,ce(b)),X::C(n,a)=>{let target=match n.as_str(){"print"=>"axi_print","len"=>"axi_len","input"=>"axi_input","str"=>"axi_string","sqrt"=>"std::sqrt","abs"=>"std::abs","floor"=>"std::floor","ceil"=>"std::ceil","round"=>"std::round","min"=>"std::min","max"=>"std::max","number"=>"std::stod","type"=>"axi_type",_=>n};format!("{}({})",target,a.iter().map(ce).collect::<Vec<_>>().join(", "))},X::A(a)=>format!("std::vector<double>{{{}}}",a.iter().map(ce).collect::<Vec<_>>().join(", "))}}
fn cb(b:&[St],d:usize,o:&mut String){let p="    ".repeat(d);for s in b{match s{
 St::L(n,x)=>o.push_str(&format!("{}auto {} = {};\n",p,n,ce(x))),
 St::F(n,a,b)=>{o.push_str(&format!("{}auto {}({}) {{\n",p,n,a.iter().map(|x|format!("auto {}",x)).collect::<Vec<_>>().join(", ")));cb(b,d+1,o);o.push_str(&format!("{}}}\n",p));}
 St::R(x)=>o.push_str(&format!("{}return {};\n",p,x.as_ref().map(ce).unwrap_or("0".into()))),St::X(x)=>o.push_str(&format!("{}{};\n",p,ce(x))),
 St::B(b)=>{o.push_str(&format!("{}{{\n",p));cb(b,d+1,o);o.push_str(&format!("{}}}\n",p));},
 St::I(c,a,b)=>{o.push_str(&format!("{}if ({}) {{\n",p,ce(c)));cb(a,d+1,o);if b.is_empty(){o.push_str(&format!("{}}}\n",p))}else{o.push_str(&format!("{}}} else {{\n",p));cb(b,d+1,o);o.push_str(&format!("{}}}\n",p))}},
 St::W(c,b)=>{o.push_str(&format!("{}while ({}) {{\n",p,ce(c)));cb(b,d+1,o);o.push_str(&format!("{}}}\n",p));}
}}}
fn cpp(b:&[St])->String{
 let mut globals=String::new();
 let mut functions=String::new();
 let mut body=String::new();
 for item in b {
  match item {
   St::L(_,_) => cb(std::slice::from_ref(item),0,&mut globals),
   St::F(name,_,statements) if name=="main" => cb(statements,1,&mut body),
   St::F(_,_,_) => cb(std::slice::from_ref(item),0,&mut functions),
   _ => cb(std::slice::from_ref(item),1,&mut body),
  }
 }
 format!("#include <iostream>\n#include <string>\n#include <vector>\n#include <cmath>\n#include <algorithm>\n#include <sstream>\ntemplate <typename T> void axi_print(const T& v) {{ std::cout << v << std::endl; }}\ninline double axi_len(const std::string& v) {{ return static_cast<double>(v.size()); }}\ntemplate <typename T> double axi_len(const std::vector<T>& v) {{ return static_cast<double>(v.size()); }}\ninline std::string axi_input() {{ std::string v; std::getline(std::cin, v); return v; }}\ntemplate <typename T> std::string axi_string(const T& v) {{ std::ostringstream s; s << v; return s.str(); }}\ntemplate <typename T> std::string axi_type(const T&) {{ return \"number\"; }}\ninline std::string axi_type(const std::string&) {{ return \"string\"; }}\ninline std::string axi_type(bool) {{ return \"boolean\"; }}\ntemplate <typename T> std::string axi_type(const std::vector<T>&) {{ return \"array\"; }}\n{}{}int main() {{\n{}    return 0;\n}}\n",globals,functions,body)
}
fn find_project_root(start:&Path)->Option<PathBuf>{
 let mut current=Some(start);
 while let Some(path)=current{
  if path.join("axi.toml").is_file(){return Some(path.to_path_buf())}
  current=path.parent();
 }
 None
}
fn import_path(from:&Path,target:&str)->Result<PathBuf,String>{
 if let Some(name)=target.strip_prefix("package:"){
  if name.is_empty()||!name.chars().all(|c|c.is_ascii_alphanumeric()||c=='_'||c=='-'){return Err(format!("Invalid package name '{}'",name))}
  let root=find_project_root(from.parent().unwrap_or(from)).ok_or("Package imports require an Axi project")?;
  let candidates=[root.join("packages").join(name).join("src/lib.al"),root.join("packages").join(name).join("lib.al"),root.join("packages").join(name).join("src/lib.axi"),root.join("packages").join(name).join("lib.axi")];
  return candidates.into_iter().find(|p|p.is_file()).ok_or_else(||format!("Package '{}' is not installed",name));
 }
 let requested=Path::new(target);
 if requested.is_absolute(){return Err("Absolute import paths are not supported".into())}
 let base=from.parent().unwrap_or(Path::new("."));
 let path=base.join(requested);
 if !matches!(path.extension().and_then(|x|x.to_str()),Some("al"|"axi")){return Err(format!("Imports must use .al or .axi: '{}'",target))}
 if path.is_file(){return Ok(path)}
 if let Ok(executable)=env::current_exe(){
  if let Some(directory)=executable.parent(){
   let standard=directory.join("stdlib").join(requested);
   if standard.is_file(){return Ok(standard)}
  }
 }
 let development=PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("stdlib").join(requested);
 if development.is_file(){return Ok(development)}
 Err(format!("Imported file '{}' was not found",path.display()))
}
fn expand_source(path:&Path,loaded:&mut std::collections::HashSet<PathBuf>,stack:&mut Vec<PathBuf>)->Result<String,String>{
 let canonical=fs::canonicalize(path).map_err(|e|format!("Cannot open {}: {}",path.display(),e))?;
 if stack.contains(&canonical){return Err(format!("Circular import detected: {}",canonical.display()))}
 if !loaded.insert(canonical.clone()){return Ok(String::new())}
 stack.push(canonical.clone());
 let text=fs::read_to_string(&canonical).map_err(|e|e.to_string())?;
 let mut combined=String::new();
 for (index,line) in text.lines().enumerate(){
  let trimmed=line.trim();
  if trimmed.starts_with("!import"){
   let rest=trimmed.strip_prefix("!import").unwrap().trim();
   if !rest.starts_with('<')||!rest.ends_with('>'){return Err(format!("{}:{}: expected !import <file.al>",canonical.display(),index+1))}
   let target=&rest[1..rest.len()-1];
   if target.is_empty(){return Err(format!("{}:{}: import path cannot be empty",canonical.display(),index+1))}
   let imported=import_path(&canonical,target).map_err(|e|format!("{}:{}: {}",canonical.display(),index+1,e))?;
   combined.push_str(&expand_source(&imported,loaded,stack)?);
   combined.push('\n');
  }else{
   combined.push_str(line);
   combined.push('\n');
  }
 }
 stack.pop();
 Ok(combined)
}
fn source(p:&str)->Result<Vec<St>,String>{
 let mut loaded=std::collections::HashSet::new();
 let mut stack=Vec::new();
 let text=expand_source(Path::new(p),&mut loaded,&mut stack)?;
 P::new(lex(&text)?).all()
}
fn compiler()->Option<PathBuf>{if let Ok(p)=env::var("PATH"){for d in env::split_paths(&p){let x=d.join("cl.exe");if x.exists(){return Some(x)}}}for r in [r"C:\Program Files\Microsoft Visual Studio\2022\Community",r"C:\Program Files\Microsoft Visual Studio\2022\Professional",r"C:\Program Files\Microsoft Visual Studio\2022\Enterprise",r"C:\Program Files\Microsoft Visual Studio\2022\BuildTools"]{if let Ok(v)=fs::read_dir(Path::new(r).join(r"VC\Tools\MSVC")){for x in v.flatten(){let c=x.path().join(r"bin\Hostx64\x64\cl.exe");if c.exists(){return Some(c)}}}}None}
#[derive(Clone,Debug)]
struct Project {
 name:String,
 entry:PathBuf,
 output:PathBuf,
 cpp_standard:String,
}
fn read_project(root:&Path)->Result<Project,String>{
 let manifest=root.join("axi.toml");
 let text=fs::read_to_string(&manifest).map_err(|e|format!("Cannot read {}: {}",manifest.display(),e))?;
 let value:toml::Value=text.parse().map_err(|e|format!("Invalid axi.toml: {}",e))?;
 let package=value.get("package").and_then(toml::Value::as_table).ok_or("axi.toml is missing [package]")?;
 let build=value.get("build").and_then(toml::Value::as_table);
 let name=package.get("name").and_then(toml::Value::as_str).ok_or("[package].name must be a string")?.to_string();
 let entry=package.get("entry").and_then(toml::Value::as_str).unwrap_or("src/main.axi");
 let output=build.and_then(|x|x.get("output")).and_then(toml::Value::as_str).unwrap_or("build");
 let cpp_standard=build.and_then(|x|x.get("cpp_standard")).and_then(toml::Value::as_str).unwrap_or("c++20");
 let compiler=build.and_then(|x|x.get("compiler")).and_then(toml::Value::as_str).unwrap_or("msvc");
 if name.trim().is_empty()||!name.chars().all(|c|c.is_ascii_alphanumeric()||c=='_'||c=='-'){return Err("[package].name must contain only ASCII letters, numbers, underscores, or hyphens".into())}
 if !["c++17","c++20","c++latest"].contains(&cpp_standard){return Err(format!("Unsupported C++ standard '{}'",cpp_standard))}
 if compiler!="msvc"{return Err(format!("Unsupported compiler '{}'; currently only 'msvc' is supported",compiler))}
 let output_path=PathBuf::from(output);
 if output_path.is_absolute()||output_path.components().any(|x|matches!(x,std::path::Component::ParentDir))||output_path.components().next()!=Some(std::path::Component::Normal(std::ffi::OsStr::new("build"))){return Err("[build].output must be inside the build directory".into())}
 Ok(Project{name,entry:PathBuf::from(entry),output:output_path,cpp_standard:cpp_standard.into()})
}
fn project_root()->Result<PathBuf,String>{
 let mut current=env::current_dir().map_err(|e|e.to_string())?;
 loop{
  if current.join("axi.toml").is_file(){return Ok(current)}
  if !current.pop(){break}
 }
 Err("axi.toml not found in this directory or its parents".into())
}
fn project_template(name:&str)->String{
 format!("[package]\nname = {:?}\nversion = \"1.0.0\"\nentry = \"src/main.axi\"\n\n[build]\noutput = \"build\"\ncpp_standard = \"c++20\"\ncompiler = \"msvc\"\n",name)
}
fn init_project(root:&Path,name:&str)->Result<(),String>{
 fs::create_dir_all(root).map_err(|e|e.to_string())?;
 let manifest=root.join("axi.toml");
 if manifest.exists(){return Err(format!("{} already exists",manifest.display()))}
 fs::write(&manifest,project_template(name)).map_err(|e|e.to_string())?;
 let src=root.join("src");
 fs::create_dir_all(&src).map_err(|e|e.to_string())?;
 let entry=src.join("main.axi");
 if !entry.exists(){fs::write(&entry,"fn main() {\n    print(\"Hello from Axi\")\n}\n").map_err(|e|e.to_string())?}
 println!("Created Axi project '{}'",name);
 println!("  {}",manifest.display());
 println!("  {}",entry.display());
 Ok(())
}
fn clean_project(root:&Path,p:&Project)->Result<(),String>{
 let output=root.join(&p.output);
 if output.exists(){fs::remove_dir_all(&output).map_err(|e|format!("Cannot remove {}: {}",output.display(),e))?}
 println!("Cleaned {}",p.output.display());
 Ok(())
}
fn project_source(root:&Path,p:&Project)->Result<Vec<St>,String>{
 let entry=root.join(&p.entry);
 source(entry.to_str().ok_or("Entry path is not valid UTF-8")?)
}
fn project_build(root:&Path,p:&Project,emoji:bool)->Result<(),String>{
 let ast=project_source(root,p)?;
 fs::create_dir_all(root.join(&p.output)).map_err(|e|e.to_string())?;
 let cpp_path=p.output.join(format!("{}.cpp",p.name));
 let exe_path=p.output.join(format!("{}.exe",p.name));
 let cpp_full=root.join(&cpp_path);
 fs::write(&cpp_full,cpp(&ast)).map_err(|e|e.to_string())?;
 #[cfg(not(windows))]
 {let _=(root,p,cpp_path,exe_path);return Err("Native project builds require Windows and MSVC".into())}
 #[cfg(windows)]
 {
  let cl=compiler().ok_or("MSVC cl.exe not found. Use an x64 Native Tools prompt.")?;
  let standard=format!("/std:{}",p.cpp_standard);
  let mut command=Command::new(cl);
  command.current_dir(root).args(["/nologo",&standard,"/EHsc"]);
  if emoji{command.arg("/utf-8");}
  command.arg(&cpp_path).arg(format!("/Fe:{}",exe_path.display()));
  let status=command.status().map_err(|e|format!("Could not start MSVC: {}",e))?;
  if !status.success(){return Err("MSVC compilation failed".into())}
  println!("Built {}",exe_path.display());
  Ok(())
 }
}
fn project_check(root:&Path,p:&Project)->Result<(),String>{
 let entry=root.join(&p.entry);
 project_source(root,p)?;
 println!("{}: syntax check passed",entry.display());
 Ok(())
}
fn project_run(root:&Path,p:&Project)->Result<(),String>{
 let ast=project_source(root,p)?;
 Vm::new().run(&ast)
}
fn copy_directory(source:&Path,destination:&Path)->Result<(),String>{
 fs::create_dir_all(destination).map_err(|e|e.to_string())?;
 for item in fs::read_dir(source).map_err(|e|e.to_string())?{
  let item=item.map_err(|e|e.to_string())?;
  let from=item.path();
  let to=destination.join(item.file_name());
  let metadata=fs::symlink_metadata(&from).map_err(|e|e.to_string())?;
  if metadata.file_type().is_symlink(){return Err(format!("Package contains an unsupported symbolic link: {}",from.display()))}
  if metadata.is_dir(){copy_directory(&from,&to)?}else{fs::copy(&from,&to).map_err(|e|e.to_string())?;}
 }
 Ok(())
}
fn install_package(root:&Path,source:&Path)->Result<(),String>{
 let source=fs::canonicalize(source).map_err(|e|format!("Cannot open package directory: {}",e))?;
 let manifest=source.join("axi.toml");
 let value:toml::Value=fs::read_to_string(&manifest).map_err(|e|format!("Cannot read package manifest: {}",e))?.parse().map_err(|e|format!("Invalid package manifest: {}",e))?;
 let package=value.get("package").and_then(toml::Value::as_table).ok_or("Package manifest is missing [package]")?;
 let name=package.get("name").and_then(toml::Value::as_str).ok_or("Package manifest is missing [package].name")?;
 if name.is_empty()||!name.chars().all(|c|c.is_ascii_alphanumeric()||c=='_'||c=='-'){return Err("Invalid package name".into())}
 let destination=root.join("packages").join(name);
 if destination.starts_with(&source){return Err("Cannot install a package into itself".into())}
 if destination.exists(){return Err(format!("Package '{}' is already installed",name))}
 if !["src/lib.al","lib.al","src/lib.axi","lib.axi"].iter().any(|p|source.join(p).is_file()){return Err("Package must provide src/lib.al, lib.al, src/lib.axi, or lib.axi".into())}
 fs::create_dir_all(destination.parent().unwrap()).map_err(|e|e.to_string())?;
 copy_directory(&source,&destination)?;
 println!("Installed package '{}'",name);
 Ok(())
}
fn uninstall_package(root:&Path,name:&str)->Result<(),String>{
 if name.is_empty()||!name.chars().all(|c|c.is_ascii_alphanumeric()||c=='_'||c=='-'){return Err("Invalid package name".into())}
 let path=root.join("packages").join(name);
 if !path.is_dir(){return Err(format!("Package '{}' is not installed",name))}
 fs::remove_dir_all(&path).map_err(|e|e.to_string())?;
 println!("Uninstalled package '{}'",name);
 Ok(())
}
fn list_packages(root:&Path)->Result<(),String>{
 let path=root.join("packages");
 if !path.is_dir(){println!("No packages installed");return Ok(())}
 let mut names=vec![];
 for item in fs::read_dir(path).map_err(|e|e.to_string())?{let item=item.map_err(|e|e.to_string())?;if item.path().is_dir(){names.push(item.file_name().to_string_lossy().to_string())}}
 names.sort();
 if names.is_empty(){println!("No packages installed")}else{for name in names{println!("{}",name)}}
 Ok(())
}
fn help(){
 println!("Axi {}\n\nProject commands:\n  axi new <name>       Create a new project\n  axi init             Initialize the current directory\n  axi build [/emoji]    Build the current project with MSVC and optional UTF-8 support\n  axi run              Run the project with the Axi interpreter\n  axi check            Check the project entry file\n  axi clean            Remove the project build directory\n  axi install <path>   Install a local package\n  axi uninstall <name> Remove a local package\n  axi list             List installed packages\n\nFile commands:\n  axi run <file.axi>\n  axi check <file.axi>\n  axi transpile <file.axi> [-o file.cpp]\n  axi build <file.axi> [/emoji]\n\nOther commands:\n  axi version",env!("CARGO_PKG_VERSION"))
}
fn main(){
 let a:Vec<String>=env::args().skip(1).collect();
 if a.is_empty(){help();return}
 let r:Result<(),String>=(||{
  match a[0].as_str(){
   "help"|"--help"|"-h"=>help(),
   "version"|"--version"=>println!("Axi {}",env!("CARGO_PKG_VERSION")),
   "new"=>{
    let name=a.get(1).ok_or("Usage: axi new <name>")?;
    let path=PathBuf::from(name);
    if path.exists(){return Err(format!("'{}' already exists",name))}
    let project_name=path.file_name().and_then(|x|x.to_str()).ok_or("Invalid project name")?;
    init_project(&path,project_name)?;
   },
   "init"=>{
    let root=env::current_dir().map_err(|e|e.to_string())?;
    let name=root.file_name().and_then(|x|x.to_str()).unwrap_or("AxiProject");
    init_project(&root,name)?;
   },
   "clean"=>{
    let root=project_root()?;
    let p=read_project(&root)?;
    clean_project(&root,&p)?;
   },
   "run"|"check"|"build"=>{
    let emoji=a.iter().skip(1).any(|x|x=="/emoji");
    let file=a.iter().skip(1).find(|x|x.as_str()!="/emoji");
    if let Some(file)=file{
     let ast=source(file)?;
     match a[0].as_str(){
      "run"=>Vm::new().run(&ast)?,
      "check"=>println!("{}: syntax check passed",file),
      "build"=>{
       #[cfg(not(windows))]
       {return Err("Native builds require Windows and MSVC".into())}
       #[cfg(windows)]
       {
        let cl=compiler().ok_or("MSVC cl.exe not found. Use an x64 Native Tools prompt.")?;
        fs::create_dir_all("build").map_err(|e|e.to_string())?;
        let cpp_path=PathBuf::from("build/axi_generated.cpp");
        let exe_path=PathBuf::from(format!("build/{}.exe",Path::new(file).file_stem().unwrap_or_default().to_string_lossy()));
        fs::write(&cpp_path,cpp(&ast)).map_err(|e|e.to_string())?;
        let mut command=Command::new(cl);
        command.args(["/nologo","/std:c++20","/EHsc"]);
        if emoji{command.arg("/utf-8");}
        let status=command.arg(&cpp_path).arg(format!("/Fe:{}",exe_path.display())).status().map_err(|e|e.to_string())?;
        if !status.success(){return Err("MSVC compilation failed".into())}
        println!("Built {}",exe_path.display());
       }
      },
      _=>()
     }
    }else{
     let root=project_root()?;
     let p=read_project(&root)?;
     match a[0].as_str(){
      "run"=>project_run(&root,&p)?,
      "check"=>project_check(&root,&p)?,
      "build"=>project_build(&root,&p,emoji)?,
      _=>()
     }
    }
   },
   "install"=>{
    let source=PathBuf::from(a.get(1).ok_or("Usage: axi install <local-package-directory>")?);
    let root=project_root()?;
    install_package(&root,&source)?;
   },
   "uninstall"=>{
    let name=a.get(1).ok_or("Usage: axi uninstall <package-name>")?;
    let root=project_root()?;
    uninstall_package(&root,name)?;
   },
   "list"=>{
    let root=project_root()?;
    list_packages(&root)?;
   },
   "transpile"=>{
    let file=a.get(1).ok_or("Usage: axi transpile <file.axi> [-o file.cpp]")?;
    let ast=source(file)?;
    let output=a.windows(2).find(|x|x[0]=="-o").map(|x|PathBuf::from(&x[1])).unwrap_or_else(||Path::new(file).with_extension("cpp"));
    if let Some(parent)=output.parent(){fs::create_dir_all(parent).map_err(|e|e.to_string())?}
    fs::write(&output,cpp(&ast)).map_err(|e|e.to_string())?;
    println!("Generated {}",output.display());
   },
   command=>return Err(format!("Unknown command '{}'",command))
  }
  Ok(())
 })();
 if let Err(e)=r{eprintln!("axi: {}",e);std::process::exit(1)}
}
