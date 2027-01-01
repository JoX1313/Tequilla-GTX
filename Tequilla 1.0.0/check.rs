// V6: limit camera steps from uneven input bursts. Hold at most one tick,
// capped at 0.020 radians per axis, without feeding output back into input.
fn split_motion(raw: i32, prior: i32, scale: f32) -> (i32,i32) {
    let cap = (0.020 / scale.abs().max(0.00001)).floor() as i32;
    let next = if raw.signum()*prior.signum() < 0 { 0 } else { (raw/4).clamp(-cap,cap) };
    (raw.saturating_sub(next).saturating_add(prior), next)
}
#[test] fn cycles() {
 for hz in [125,1000] {
 for fps in [15,18,31,60] {
 let (mut c,mut a,mut b)=(0,0,0);
 for i in 0..fps*4 {
 let x=((i+1)*hz/fps-i*hz/fps)*if i%17<8 {2} else {-2};
 let (r,n)=split_motion(x,c,0.0015);
 assert!(n.abs()<=13); a+=x;b+=r;c=n;
 }
 assert_eq!(split_motion(0,c,0.0015),(a-b,0));
 }}
}
#[test] fn spikes() {
 assert_eq!(split_motion(100,0,0.0015),(87,13));
 assert_eq!(split_motion(-100,13,0.0015),(-87,0));
 assert_eq!(split_motion(1,0,0.0015),(1,0));
}
