use std::hint::black_box;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::time::Instant;

#[derive(Clone, Copy)]
struct Stats { mean:f64, median:f64, stddev:f64, p95:f64 }

fn percentile(sorted:&[f64], p:f64)->f64 {
    let rank=((sorted.len() as f64*p).ceil() as usize).max(1);
    sorted[rank.min(sorted.len())-1]
}
fn summarize(samples:&[f64])->Stats {
    let mut sorted=samples.to_vec();
    sorted.sort_by(f64::total_cmp);
    let mean=samples.iter().sum::<f64>()/samples.len() as f64;
    let variance=samples.iter().map(|x|(x-mean).powi(2)).sum::<f64>()/samples.len() as f64;
    Stats{mean,median:percentile(&sorted,0.5),stddev:variance.sqrt(),p95:percentile(&sorted,0.95)}
}
fn cpu_kernel(iterations:u64)->u64 {
    let mut x=0x9e37_79b9_7f4a_7c15_u64;
    for i in 0..iterations {
        x^=i.wrapping_add(0x517c_c1b7_2722_0a95);
        x=x.rotate_left(13).wrapping_mul(0x9e37_79b1_85eb_ca87);
        x^=x>>29;
    }
    black_box(x)
}
fn measure_cpu(iterations:u64,warmups:usize,samples:usize)->Vec<f64>{
    for _ in 0..warmups { black_box(cpu_kernel(iterations)); }
    (0..samples).map(|_|{
        let start=Instant::now(); black_box(cpu_kernel(iterations));
        start.elapsed().as_secs_f64()*1000.0
    }).collect()
}
fn read_u64(s:&mut TcpStream)->std::io::Result<u64>{
    let mut b=[0u8;8];s.read_exact(&mut b)?;Ok(u64::from_be_bytes(b))
}
fn write_u64(s:&mut TcpStream,v:u64)->std::io::Result<()>{
    s.write_all(&v.to_be_bytes())
}
fn serve(address:&str)->std::io::Result<()>{
    let listener=TcpListener::bind(address)?;
    eprintln!("TCP benchmark receiver listening on {}",listener.local_addr()?);
    for incoming in listener.incoming(){
        let mut stream=incoming?;stream.set_nodelay(true)?;
        loop {
            let length=match read_u64(&mut stream){
                Ok(v)=>v,
                Err(e) if e.kind()==std::io::ErrorKind::UnexpectedEof=>break,
                Err(e)=>return Err(e),
            };
            let mut remaining=length;let mut buffer=[0u8;65536];
            while remaining>0{
                let take=remaining.min(buffer.len() as u64) as usize;
                stream.read_exact(&mut buffer[..take])?;remaining-=take as u64;
            }
            write_u64(&mut stream,length)?;stream.flush()?;
        }
    }
    Ok(())
}
fn network_measure(address:&str,bytes:u64,samples:usize,from:&str,to:&str)->std::io::Result<()>{
    if bytes==0{return Err(std::io::Error::new(std::io::ErrorKind::InvalidInput,"--bytes must be > 0"));}
    let mut stream=TcpStream::connect(address)?;stream.set_nodelay(true)?;
    let mut latency_samples=Vec::with_capacity(10);
    for _ in 0..10{
        let start=Instant::now();write_u64(&mut stream,0)?;stream.flush()?;
        if read_u64(&mut stream)?!=0{return Err(std::io::Error::other("invalid ping response"));}
        latency_samples.push(start.elapsed().as_secs_f64()*1000.0);
    }
    let payload=[0xA5u8;65536];let mut transfer_samples=Vec::with_capacity(samples);
    for _ in 0..samples{
        let start=Instant::now();write_u64(&mut stream,bytes)?;
        let mut remaining=bytes;
        while remaining>0{
            let take=remaining.min(payload.len() as u64) as usize;
            stream.write_all(&payload[..take])?;remaining-=take as u64;
        }
        stream.flush()?;
        if read_u64(&mut stream)?!=bytes{return Err(std::io::Error::other("invalid transfer acknowledgement"));}
        transfer_samples.push(start.elapsed().as_secs_f64()*1000.0);
    }
    let latency=summarize(&latency_samples);let transfer=summarize(&transfer_samples);
    if transfer.median<=latency.median{return Err(std::io::Error::other("transfer sample did not exceed latency; increase --bytes"));}
    eprintln!("link_stats,from={},to={},bytes={},samples={},mean_ms={:.6},median_ms={:.6},stddev_ms={:.6},p95_ms={:.6},latency_median_ms={:.6}",
        from,to,bytes,samples,transfer.mean,transfer.median,transfer.stddev,transfer.p95,latency.median);
    println!("link,{},{},{},{:.6},{:.6}",from,to,bytes,transfer.median,latency.median);
    Ok(())
}
fn value(args:&[String],key:&str,default:&str)->String{
    args.iter().position(|a|a==key).and_then(|i|args.get(i+1)).cloned().unwrap_or_else(||default.to_owned())
}
fn usage(){
    eprintln!("crusade-host-bench [--node-id ID] [--reference-cpu-ms MS] [--iterations N] [--warmups N] [--samples N]");
    eprintln!("  [--listen ADDRESS | --connect ADDRESS --from-node ID --to-node ID --bytes N]");
    eprintln!("GPU measurement is unsupported until a real GPU backend exists.");
}
fn run()->Result<(),String>{
    let args:Vec<String>=std::env::args().skip(1).collect();
    if args.iter().any(|a|a=="--help"||a=="-h"){usage();return Ok(());}
    if args.iter().any(|a|a=="--gpu"){return Err("GPU benchmark unavailable: no real GPU backend exists; no GPU calibration row emitted.".into());}
    if let Some(i)=args.iter().position(|a|a=="--listen"){
        return serve(args.get(i+1).ok_or("--listen requires address")?).map_err(|e|e.to_string());
    }
    let node=value(&args,"--node-id","node-a");
    let reference:f64=value(&args,"--reference-cpu-ms","100").parse().map_err(|_|"invalid --reference-cpu-ms")?;
    let iterations:u64=value(&args,"--iterations","20000000").parse().map_err(|_|"invalid --iterations")?;
    let warmups:usize=value(&args,"--warmups","2").parse().map_err(|_|"invalid --warmups")?;
    let samples:usize=value(&args,"--samples","9").parse().map_err(|_|"invalid --samples")?;
    if node.is_empty()||!reference.is_finite()||reference<=0.0||iterations==0||samples<2{return Err("invalid node/reference/iterations; at least 2 samples required".into());}
    let stats=summarize(&measure_cpu(iterations,warmups,samples));
    eprintln!("host,os={},arch={},logical_cpus={},package_version={},iterations={},warmups={},samples={}",
        std::env::consts::OS,std::env::consts::ARCH,std::thread::available_parallelism().map(|n|n.get()).unwrap_or(0),
        env!("CARGO_PKG_VERSION"),iterations,warmups,samples);
    eprintln!("cpu_stats,node={},mean_ms={:.6},median_ms={:.6},stddev_ms={:.6},p95_ms={:.6}",
        node,stats.mean,stats.median,stats.stddev,stats.p95);
    println!("cpu,{},{:.6},{:.6}",node,reference,stats.median);
    if let Some(i)=args.iter().position(|a|a=="--connect"){
        let address=args.get(i+1).ok_or("--connect requires address")?;
        let from=value(&args,"--from-node","");let to=value(&args,"--to-node","");
        if from.is_empty()||to.is_empty()||from==to{return Err("--connect requires distinct --from-node and --to-node".into());}
        let bytes:u64=value(&args,"--bytes","67108864").parse().map_err(|_|"invalid --bytes")?;
        network_measure(address,bytes,samples,&from,&to).map_err(|e|format!("TCP benchmark failed: {e}"))?;
    }
    Ok(())
}
fn main(){
    if let Err(e)=run(){eprintln!("error: {e}");usage();std::process::exit(2);}
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn statistics_are_deterministic(){
        let s=summarize(&[1.0,2.0,3.0,4.0,100.0]);
        assert_eq!(s.median,3.0);assert_eq!(s.mean,22.0);assert_eq!(s.p95,100.0);assert!(s.stddev>0.0);
    }
    #[test]fn cpu_kernel_is_deterministic(){assert_eq!(cpu_kernel(10000),cpu_kernel(10000));}
}
