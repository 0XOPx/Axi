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
 fn call(&mut self,n:&str,a:Vec<V>)->Result<V,String>{match n{"print"=>{println!("{}",a.first().unwrap_or(&V::Z));return Ok(V::Z)},"len"=>return match a.first(){Some(V::S(s))=>Ok(V::N(s.chars().count()as f64)),Some(V::A(v))=>Ok(V::N(v.len()as f64)),_=>Err("len expects string or array".into())},"input"=>{let mut s=String::new();std::io::stdin().read_line(&mut s).map_err(|e|e.to_string())?;return Ok(V::S(s.trim_end().into()))},_=>()}
 let f=self.f.get(n).ok_or_else(||format!("Unknown function '{}'",n))?.clone();if f.p.len()!=a.len(){return Err(format!("{} expects {} arguments",n,f.p.len()))}self.s.push(HashMap::new());for(p,v)in f.p.into_iter().zip(a){self.s.last_mut().unwrap().insert(p,v);}self.r=None;self.block(&f.b)?;let v=self.r.take().unwrap_or(V::Z);self.s.pop();Ok(v)}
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
fn ce(x:&X)->String{match x{X::N(n)=>n.to_string(),X::S(s)=>format!("std::string({:?})",s),X::B(b)=>b.to_string(),X::V(n)=>n.clone(),X::U(o,x)=>format!("({}{})",o,ce(x)),X::D(a,o,b)=>format!("({} {} {})",ce(a),o,ce(b)),X::C(n,a)=>format!("{}({})",if n=="print"{"axi_print"}else{n},a.iter().map(ce).collect::<Vec<_>>().join(", ")),X::A(a)=>format!("std::vector<double>{{{}}}",a.iter().map(ce).collect::<Vec<_>>().join(", "))}}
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
 format!("#include <iostream>\n#include <string>\n#include <vector>\ntemplate <typename T> void axi_print(const T& v) {{ std::cout << v << std::endl; }}\n{}{}int main() {{\n{}    return 0;\n}}\n",globals,functions,body)
}
fn source(p:&str)->Result<Vec<St>,String>{let s=fs::read_to_string(p).map_err(|e|e.to_string())?;P::new(lex(&s)?).all()}
fn compiler()->Option<PathBuf>{if let Ok(p)=env::var("PATH"){for d in env::split_paths(&p){let x=d.join("cl.exe");if x.exists(){return Some(x)}}}for r in [r"C:\Program Files\Microsoft Visual Studio\2022\Community",r"C:\Program Files\Microsoft Visual Studio\2022\Professional",r"C:\Program Files\Microsoft Visual Studio\2022\Enterprise",r"C:\Program Files\Microsoft Visual Studio\2022\BuildTools"]{if let Ok(v)=fs::read_dir(Path::new(r).join(r"VC\Tools\MSVC")){for x in v.flatten(){let c=x.path().join(r"bin\Hostx64\x64\cl.exe");if c.exists(){return Some(c)}}}}None}
fn help(){println!("Axi {}\naxi run <file.axi>\naxi check <file.axi>\naxi transpile <file.axi> [-o file.cpp]\naxi build <file.axi>\naxi version",env!("CARGO_PKG_VERSION"))}
fn main(){let a:Vec<String>=env::args().skip(1).collect();if a.is_empty(){help();return}let r:Result<(),String>=(||{match a[0].as_str(){
 "help"|"--help"|"-h"=>help(),"version"|"--version"=>println!("Axi {}",env!("CARGO_PKG_VERSION")),
 "run"|"check"|"transpile"|"build"=>{let f=a.get(1).ok_or("Expected source file")?;let ast=source(f)?;match a[0].as_str(){
 "run"=>Vm::new().run(&ast)?,"check"=>println!("{}: syntax check passed",f),
 "transpile"=>{let out=a.windows(2).find(|x|x[0]=="-o").map(|x|PathBuf::from(&x[1])).unwrap_or_else(||Path::new(f).with_extension("cpp"));if let Some(p)=out.parent(){fs::create_dir_all(p).map_err(|e|e.to_string())?}fs::write(&out,cpp(&ast)).map_err(|e|e.to_string())?;println!("Generated {}",out.display())},
 "build"=>{#[cfg(not(windows))]{return Err("Native builds require Windows and MSVC".into())}#[cfg(windows)]{let cl=compiler().ok_or("MSVC cl.exe not found. Use an x64 Native Tools prompt.")?;fs::create_dir_all("build").map_err(|e|e.to_string())?;let c=PathBuf::from("build/axi_generated.cpp");let e=PathBuf::from(format!("build/{}.exe",Path::new(f).file_stem().unwrap_or_default().to_string_lossy()));fs::write(&c,cpp(&ast)).map_err(|e|e.to_string())?;let s=Command::new(cl).args(["/nologo","/std:c++20","/EHsc"]).arg(&c).arg(format!("/Fe:{}",e.display())).status().map_err(|e|e.to_string())?;if !s.success(){return Err("MSVC compilation failed".into())}println!("Built {}",e.display())}}
 _=>()}}
 x=>return Err(format!("Unknown command '{}'",x))}Ok(())})();if let Err(e)=r{eprintln!("axi: {}",e);std::process::exit(1)}}
