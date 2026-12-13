#![allow(warnings)]
use recomp_runtime::Cpu;
use super::*;

pub fn f_1116845a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116845a); }
 let mut pc: u32 = 0x1116845a;
 loop { match pc {
 0x1116845a => {
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11168466); f_111682b0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116846a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116846a); }
 let mut pc: u32 = 0x1116846a;
 loop { match pc {
 0x1116846a => {
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11168476); f_111682b0(cpu);
  { let v = cpu.rf80(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116847e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116847e); }
 let mut pc: u32 = 0x1116847e;
 loop { match pc {
 0x1116847e => {
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1116848a); f_111682b0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116848e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116848e); }
 let mut pc: u32 = 0x1116848e;
 loop { match pc {
 0x1116848e => {
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x111684a2); f_111682b0(cpu);
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.rf80(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(2); cpu.set_st(0, b); cpu.set_st(2, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111684ae(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111684ae); }
 let mut pc: u32 = 0x111684ae;
 loop { match pc {
 0x111684ae => {
  { let v: u32 = cpu.esp.wrapping_add(0x2cu32); cpu.esp = v; }
  cpu.unimplemented(0x111684b1, "Int");
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x111684c1); f_111682b0(cpu);
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.rf80(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(2); cpu.set_st(0, b); cpu.set_st(2, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111684cd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111684cd); }
 let mut pc: u32 = 0x111684cd;
 loop { match pc {
 0x111684cd => {
  { let v: u32 = cpu.esp.wrapping_add(0x2cu32); cpu.esp = v; }
  cpu.unimplemented(0x111684d0, "Int");
  { let a = cpu.st(0); let b = cpu.st(2); cpu.set_st(0, b); cpu.set_st(2, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x111684e8); f_111682b0(cpu);
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.rf80(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111684f2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111684f2); }
 let mut pc: u32 = 0x111684f2;
 loop { match pc {
 0x111684f2 => {
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11168500); f_111682b0(cpu);
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11168506(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11168506); }
 let mut pc: u32 = 0x11168506;
 loop { match pc {
 0x11168506 => {
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11168514); f_111682b0(cpu);
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.rf80(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116851e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116851e); }
 let mut pc: u32 = 0x1116851e;
 loop { match pc {
 0x1116851e => {
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1116852c); f_111682b0(cpu);
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11168532(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11168532); }
 let mut pc: u32 = 0x11168532;
 loop { match pc {
 0x11168532 => {
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(2); cpu.set_st(0, b); cpu.set_st(2, a); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11168546); f_111682b0(cpu);
  { let a = cpu.st(0); let b = cpu.st(2); cpu.set_st(0, b); cpu.set_st(2, a); }
  { let v = cpu.rf80(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(3); cpu.set_st(0, b); cpu.set_st(3, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11168552(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11168552); }
 let mut pc: u32 = 0x11168552;
 loop { match pc {
 0x11168552 => {
  { let v: u32 = cpu.esp.wrapping_add(0x2cu32); cpu.esp = v; }
  cpu.unimplemented(0x11168555, "Int");
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(2); cpu.set_st(0, b); cpu.set_st(2, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11168565); f_111682b0(cpu);
  { let a = cpu.st(0); let b = cpu.st(2); cpu.set_st(0, b); cpu.set_st(2, a); }
  { let v = cpu.rf80(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(3); cpu.set_st(0, b); cpu.set_st(3, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11168571(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11168571); }
 let mut pc: u32 = 0x11168571;
 loop { match pc {
 0x11168571 => {
  { let v: u32 = cpu.esp.wrapping_add(0x2cu32); cpu.esp = v; }
  cpu.unimplemented(0x11168574, "Int");
  { let a = cpu.st(0); let b = cpu.st(3); cpu.set_st(0, b); cpu.set_st(3, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(2); cpu.set_st(0, b); cpu.set_st(2, a); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1116858c); f_111682b0(cpu);
  { let a = cpu.st(0); let b = cpu.st(2); cpu.set_st(0, b); cpu.set_st(2, a); }
  { let v = cpu.rf80(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11168596(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11168596); }
 let mut pc: u32 = 0x11168596;
 loop { match pc {
 0x11168596 => {
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(2); cpu.set_st(0, b); cpu.set_st(2, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x111685a4); f_111682b0(cpu);
  { let a = cpu.st(0); let b = cpu.st(2); cpu.set_st(0, b); cpu.set_st(2, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111685aa(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111685aa); }
 let mut pc: u32 = 0x111685aa;
 loop { match pc {
 0x111685aa => {
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(2); cpu.set_st(0, b); cpu.set_st(2, a); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x111685b8); f_111682b0(cpu);
  { let a = cpu.st(0); let b = cpu.st(2); cpu.set_st(0, b); cpu.set_st(2, a); }
  { let v = cpu.rf80(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111685c2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111685c2); }
 let mut pc: u32 = 0x111685c2;
 loop { match pc {
 0x111685c2 => {
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(2); cpu.set_st(0, b); cpu.set_st(2, a); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x111685d0); f_111682b0(cpu);
  { let a = cpu.st(0); let b = cpu.st(2); cpu.set_st(0, b); cpu.set_st(2, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111685d6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111685d6); }
 let mut pc: u32 = 0x111685d6;
 loop { match pc {
 0x111685d6 => {
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(3); cpu.set_st(0, b); cpu.set_st(3, a); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x111685ea); f_111682b0(cpu);
  { let a = cpu.st(0); let b = cpu.st(3); cpu.set_st(0, b); cpu.set_st(3, a); }
  { let v = cpu.rf80(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(4); cpu.set_st(0, b); cpu.set_st(4, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111685f6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111685f6); }
 let mut pc: u32 = 0x111685f6;
 loop { match pc {
 0x111685f6 => {
  { let v: u32 = cpu.esp.wrapping_add(0x2cu32); cpu.esp = v; }
  cpu.unimplemented(0x111685f9, "Int");
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(3); cpu.set_st(0, b); cpu.set_st(3, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11168609); f_111682b0(cpu);
  { let a = cpu.st(0); let b = cpu.st(3); cpu.set_st(0, b); cpu.set_st(3, a); }
  { let v = cpu.rf80(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(4); cpu.set_st(0, b); cpu.set_st(4, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11168615(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11168615); }
 let mut pc: u32 = 0x11168615;
 loop { match pc {
 0x11168615 => {
  { let v: u32 = cpu.esp.wrapping_add(0x2cu32); cpu.esp = v; }
  cpu.unimplemented(0x11168618, "Int");
  { let a = cpu.st(0); let b = cpu.st(4); cpu.set_st(0, b); cpu.set_st(4, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(3); cpu.set_st(0, b); cpu.set_st(3, a); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11168630); f_111682b0(cpu);
  { let a = cpu.st(0); let b = cpu.st(3); cpu.set_st(0, b); cpu.set_st(3, a); }
  { let v = cpu.rf80(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116863a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116863a); }
 let mut pc: u32 = 0x1116863a;
 loop { match pc {
 0x1116863a => {
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(3); cpu.set_st(0, b); cpu.set_st(3, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11168648); f_111682b0(cpu);
  { let a = cpu.st(0); let b = cpu.st(3); cpu.set_st(0, b); cpu.set_st(3, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116864e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116864e); }
 let mut pc: u32 = 0x1116864e;
 loop { match pc {
 0x1116864e => {
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(3); cpu.set_st(0, b); cpu.set_st(3, a); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1116865c); f_111682b0(cpu);
  { let a = cpu.st(0); let b = cpu.st(3); cpu.set_st(0, b); cpu.set_st(3, a); }
  { let v = cpu.rf80(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11168666(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11168666); }
 let mut pc: u32 = 0x11168666;
 loop { match pc {
 0x11168666 => {
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(3); cpu.set_st(0, b); cpu.set_st(3, a); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11168674); f_111682b0(cpu);
  { let a = cpu.st(0); let b = cpu.st(3); cpu.set_st(0, b); cpu.set_st(3, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116867a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116867a); }
 let mut pc: u32 = 0x1116867a;
 loop { match pc {
 0x1116867a => {
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(4); cpu.set_st(0, b); cpu.set_st(4, a); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1116868e); f_111682b0(cpu);
  { let a = cpu.st(0); let b = cpu.st(4); cpu.set_st(0, b); cpu.set_st(4, a); }
  { let v = cpu.rf80(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(5); cpu.set_st(0, b); cpu.set_st(5, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116869a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116869a); }
 let mut pc: u32 = 0x1116869a;
 loop { match pc {
 0x1116869a => {
  { let v: u32 = cpu.esp.wrapping_add(0x2cu32); cpu.esp = v; }
  cpu.unimplemented(0x1116869d, "Int");
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(4); cpu.set_st(0, b); cpu.set_st(4, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x111686ad); f_111682b0(cpu);
  { let a = cpu.st(0); let b = cpu.st(4); cpu.set_st(0, b); cpu.set_st(4, a); }
  { let v = cpu.rf80(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(5); cpu.set_st(0, b); cpu.set_st(5, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111686b9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111686b9); }
 let mut pc: u32 = 0x111686b9;
 loop { match pc {
 0x111686b9 => {
  { let v: u32 = cpu.esp.wrapping_add(0x2cu32); cpu.esp = v; }
  cpu.unimplemented(0x111686bc, "Int");
  { let a = cpu.st(0); let b = cpu.st(5); cpu.set_st(0, b); cpu.set_st(5, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(4); cpu.set_st(0, b); cpu.set_st(4, a); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x111686d4); f_111682b0(cpu);
  { let a = cpu.st(0); let b = cpu.st(4); cpu.set_st(0, b); cpu.set_st(4, a); }
  { let v = cpu.rf80(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111686de(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111686de); }
 let mut pc: u32 = 0x111686de;
 loop { match pc {
 0x111686de => {
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(4); cpu.set_st(0, b); cpu.set_st(4, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x111686ec); f_111682b0(cpu);
  { let a = cpu.st(0); let b = cpu.st(4); cpu.set_st(0, b); cpu.set_st(4, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111686f2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111686f2); }
 let mut pc: u32 = 0x111686f2;
 loop { match pc {
 0x111686f2 => {
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(4); cpu.set_st(0, b); cpu.set_st(4, a); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11168700); f_111682b0(cpu);
  { let a = cpu.st(0); let b = cpu.st(4); cpu.set_st(0, b); cpu.set_st(4, a); }
  { let v = cpu.rf80(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116870a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116870a); }
 let mut pc: u32 = 0x1116870a;
 loop { match pc {
 0x1116870a => {
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(4); cpu.set_st(0, b); cpu.set_st(4, a); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11168718); f_111682b0(cpu);
  { let a = cpu.st(0); let b = cpu.st(4); cpu.set_st(0, b); cpu.set_st(4, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116871e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116871e); }
 let mut pc: u32 = 0x1116871e;
 loop { match pc {
 0x1116871e => {
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(5); cpu.set_st(0, b); cpu.set_st(5, a); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11168732); f_111682b0(cpu);
  { let a = cpu.st(0); let b = cpu.st(5); cpu.set_st(0, b); cpu.set_st(5, a); }
  { let v = cpu.rf80(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(6); cpu.set_st(0, b); cpu.set_st(6, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116873e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116873e); }
 let mut pc: u32 = 0x1116873e;
 loop { match pc {
 0x1116873e => {
  { let v: u32 = cpu.esp.wrapping_add(0x2cu32); cpu.esp = v; }
  cpu.unimplemented(0x11168741, "Int");
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(5); cpu.set_st(0, b); cpu.set_st(5, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11168751); f_111682b0(cpu);
  { let a = cpu.st(0); let b = cpu.st(5); cpu.set_st(0, b); cpu.set_st(5, a); }
  { let v = cpu.rf80(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(6); cpu.set_st(0, b); cpu.set_st(6, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116875d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116875d); }
 let mut pc: u32 = 0x1116875d;
 loop { match pc {
 0x1116875d => {
  { let v: u32 = cpu.esp.wrapping_add(0x2cu32); cpu.esp = v; }
  cpu.unimplemented(0x11168760, "Int");
  { let a = cpu.st(0); let b = cpu.st(6); cpu.set_st(0, b); cpu.set_st(6, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(5); cpu.set_st(0, b); cpu.set_st(5, a); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11168778); f_111682b0(cpu);
  { let a = cpu.st(0); let b = cpu.st(5); cpu.set_st(0, b); cpu.set_st(5, a); }
  { let v = cpu.rf80(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11168782(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11168782); }
 let mut pc: u32 = 0x11168782;
 loop { match pc {
 0x11168782 => {
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(5); cpu.set_st(0, b); cpu.set_st(5, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11168790); f_111682b0(cpu);
  { let a = cpu.st(0); let b = cpu.st(5); cpu.set_st(0, b); cpu.set_st(5, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11168796(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11168796); }
 let mut pc: u32 = 0x11168796;
 loop { match pc {
 0x11168796 => {
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(5); cpu.set_st(0, b); cpu.set_st(5, a); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x111687a4); f_111682b0(cpu);
  { let a = cpu.st(0); let b = cpu.st(5); cpu.set_st(0, b); cpu.set_st(5, a); }
  { let v = cpu.rf80(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111687ae(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111687ae); }
 let mut pc: u32 = 0x111687ae;
 loop { match pc {
 0x111687ae => {
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(5); cpu.set_st(0, b); cpu.set_st(5, a); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x111687bc); f_111682b0(cpu);
  { let a = cpu.st(0); let b = cpu.st(5); cpu.set_st(0, b); cpu.set_st(5, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111687c2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111687c2); }
 let mut pc: u32 = 0x111687c2;
 loop { match pc {
 0x111687c2 => {
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(6); cpu.set_st(0, b); cpu.set_st(6, a); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x111687d6); f_111682b0(cpu);
  { let a = cpu.st(0); let b = cpu.st(6); cpu.set_st(0, b); cpu.set_st(6, a); }
  { let v = cpu.rf80(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(7); cpu.set_st(0, b); cpu.set_st(7, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111687e2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111687e2); }
 let mut pc: u32 = 0x111687e2;
 loop { match pc {
 0x111687e2 => {
  { let v: u32 = cpu.esp.wrapping_add(0x2cu32); cpu.esp = v; }
  cpu.unimplemented(0x111687e5, "Int");
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(6); cpu.set_st(0, b); cpu.set_st(6, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x111687f5); f_111682b0(cpu);
  { let a = cpu.st(0); let b = cpu.st(6); cpu.set_st(0, b); cpu.set_st(6, a); }
  { let v = cpu.rf80(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(7); cpu.set_st(0, b); cpu.set_st(7, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11168801(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11168801); }
 let mut pc: u32 = 0x11168801;
 loop { match pc {
 0x11168801 => {
  { let v: u32 = cpu.esp.wrapping_add(0x2cu32); cpu.esp = v; }
  cpu.unimplemented(0x11168804, "Int");
  { let a = cpu.st(0); let b = cpu.st(7); cpu.set_st(0, b); cpu.set_st(7, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(6); cpu.set_st(0, b); cpu.set_st(6, a); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1116881c); f_111682b0(cpu);
  { let a = cpu.st(0); let b = cpu.st(6); cpu.set_st(0, b); cpu.set_st(6, a); }
  { let v = cpu.rf80(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11168826(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11168826); }
 let mut pc: u32 = 0x11168826;
 loop { match pc {
 0x11168826 => {
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(6); cpu.set_st(0, b); cpu.set_st(6, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11168834); f_111682b0(cpu);
  { let a = cpu.st(0); let b = cpu.st(6); cpu.set_st(0, b); cpu.set_st(6, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116883a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116883a); }
 let mut pc: u32 = 0x1116883a;
 loop { match pc {
 0x1116883a => {
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(6); cpu.set_st(0, b); cpu.set_st(6, a); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11168848); f_111682b0(cpu);
  { let a = cpu.st(0); let b = cpu.st(6); cpu.set_st(0, b); cpu.set_st(6, a); }
  { let v = cpu.rf80(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11168852(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11168852); }
 let mut pc: u32 = 0x11168852;
 loop { match pc {
 0x11168852 => {
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(6); cpu.set_st(0, b); cpu.set_st(6, a); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11168860); f_111682b0(cpu);
  { let a = cpu.st(0); let b = cpu.st(6); cpu.set_st(0, b); cpu.set_st(6, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11168aa1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11168aa1); }
 let mut pc: u32 = 0x11168aa1;
 loop { match pc {
 0x11168aa1 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x2cu32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11168ab1); f_111682b0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11168ab6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11168ab6); }
 let mut pc: u32 = 0x11168ab6;
 loop { match pc {
 0x11168ab6 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x16u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax ^ 0x700u32; cpu.eax = v; }
  { cpu.and32(cpu.eax, 0x700u32); }
  if !cpu.zf { pc = 0x11168c50; continue; }
  pc = 0x11168acd; continue;
 }
 0x11168acd => {
  { let v: u32 = cpu.shr32(cpu.eax, 11u32); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xfu32; cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x1118413cu32.wrapping_add(cpu.eax)), 0x0u8); }
  if cpu.zf { pc = 0x11168c50; continue; }
  pc = 0x11168ae0; continue;
 }
 0x11168ae0 => {
  { let v: u32 = cpu.r32(0x16u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x7fff0000u32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x7fff0000u32); }
  if cpu.zf { pc = 0x11168c50; continue; }
  pc = 0x11168af4; continue;
 }
 0x11168af4 => {
  { let v: u32 = cpu.r32(0x2eu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, 0x7fff0000u32); cpu.eax = v; }
  if cpu.zf { pc = 0x11168c50; continue; }
  pc = 0x11168b03; continue;
 }
 0x11168b03 => {
  { cpu.sub32(cpu.eax, 0x7fff0000u32); }
  if cpu.zf { pc = 0x11168c50; continue; }
  pc = 0x11168b0e; continue;
 }
 0x11168b0e => {
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x11168c50; continue; }
  pc = 0x11168b1a; continue;
 }
 0x11168b1a => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x11168c50; continue; }
  pc = 0x11168b26; continue;
 }
 0x11168b26 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x7fffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x3fu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx & 0x7fffu32; cpu.ebx = v; }
  { let v: u32 = cpu.sub32(cpu.ebx, cpu.eax); cpu.ebx = v; }
  if (!cpu.cf && !cpu.zf) { pc = 0x11168b9e; continue; }
  pc = 0x11168b40; continue;
 }
 0x11168b40 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x7fffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0xau32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx & 0x7fffu32; cpu.ebx = v; }
  { let v: u32 = cpu.sub32(cpu.ebx, cpu.eax); cpu.ebx = v; }
  if cpu.sf { pc = 0x11168c50; continue; }
  pc = 0x11168b5e; continue;
 }
 0x11168b5e => {
  { let v = cpu.rf80(0x28u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx & 0x7fffu32; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.ebx.wrapping_sub(cpu.eax); cpu.ebx = v; }
  { let v: u32 = cpu.ebx & 0x7u32; cpu.ebx = v; }
  { let v: u32 = cpu.ebx | 0x4u32; cpu.ebx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.ebx); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ebx & 0x8000u32; cpu.ebx = v; }
  { let v: u32 = cpu.ecx | cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf80(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { cpu.fprem(); }
  { let v = cpu.st(0); cpu.wf80(0x28u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  pc = 0x11168b40; continue;
 }
 0x11168b9e => {
  { cpu.and32(cpu.edx, 0x2u32); }
  if !cpu.zf { pc = 0x11168bae; continue; }
  pc = 0x11168ba6; continue;
 }
 0x11168ba6 => {
  { let v = cpu.rf80(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf80(0x1cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x11168bae; continue;
 }
 0x11168bae => {
  { let v = cpu.fpu_control; cpu.w16(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax | 0x33fu32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { cpu.fpu_control = cpu.r16(0x38u32.wrapping_add(cpu.esp)); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x7fffu32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx & 0x7fffu32; cpu.ebx = v; }
  { let v: u32 = cpu.ebx.wrapping_sub(cpu.eax); cpu.ebx = v; }
  { let v: u32 = cpu.ebx & 0x3fu32; cpu.ebx = v; }
  { let v: u32 = cpu.ebx | 0x20u32; cpu.ebx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x1u32); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx & 0x7fffu32; cpu.ebx = v; }
  { let v: u32 = cpu.eax & 0x8000u32; cpu.eax = v; }
  { let v: u32 = cpu.ebx | cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf80(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0).abs(); cpu.set_st(0, v); }
  { let v = cpu.rf80(0x28u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0).abs(); cpu.set_st(0, v); }
  pc = 0x11168c08; continue;
 }
 0x11168c08 => {
  { let a = cpu.st(0); let b = cpu.st(1); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v: u32 = cpu.and32(cpu.eax, 0x100u32); cpu.eax = v; }
  if !cpu.zf { pc = 0x11168c15; continue; }
  pc = 0x11168c13; continue;
 }
 0x11168c13 => {
  { let v = cpu.st(0) - cpu.st(1); cpu.set_st(0, v); }
  pc = 0x11168c15; continue;
 }
 0x11168c15 => {
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0) * cpu.rf64(0x1118416cu32); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v: u32 = cpu.sub32(cpu.ecx, 0x1u32); cpu.ecx = v; }
  if !cpu.zf { pc = 0x11168c08; continue; }
  pc = 0x11168c24; continue;
 }
 0x11168c24 => {
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.st(0); cpu.wf80(0x28u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf80(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.rf80(0x11184174u32); cpu.fpush(v); }
  { cpu.fprem(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf80(0x28u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { cpu.fpu_control = cpu.r16(0x34u32.wrapping_add(cpu.esp)); }
  { let v: u32 = cpu.and32(cpu.ebx, 0x8000u32); cpu.ebx = v; }
  if cpu.zf { pc = 0x11168c5a; continue; }
  pc = 0x11168c4c; continue;
 }
 0x11168c4c => {
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  pc = 0x11168c5a; continue;
 }
 0x11168c50 => {
  { let v = cpu.rf80(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.rf80(0x28u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { cpu.fprem(); }
  pc = 0x11168c5a; continue;
 }
 0x11168c5a => {
  { cpu.and32(cpu.edx, 0x3u32); }
  if cpu.zf { pc = 0x11168cb8; continue; }
  pc = 0x11168c62; continue;
 }
 0x11168c62 => {
  { let v = cpu.fstatus(); cpu.w16(0x3cu32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.edx, 0x1u32); }
  if cpu.zf { pc = 0x11168c8d; continue; }
  pc = 0x11168c6e; continue;
 }
 0x11168c6e => {
  { let v = cpu.fpu_control; cpu.w16(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax | 0x300u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { cpu.fpu_control = cpu.r16(0x38u32.wrapping_add(cpu.esp)); }
  { let v = cpu.st(0) * cpu.rf64(0x1118415cu32); cpu.set_st(0, v); }
  { cpu.fpu_control = cpu.r16(0x34u32.wrapping_add(cpu.esp)); }
  pc = 0x11168c8d; continue;
 }
 0x11168c8d => {
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf80(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v: u32 = cpu.eax & 0x4300u32; cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x1cu32); cpu.esp = v; }
  cpu.unimplemented(0x11168ca3, "Fnstenv");
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)) & 0xbcffu32; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)) | cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  cpu.unimplemented(0x11168cb2, "Fldenv");
  { let v: u32 = cpu.add32(cpu.esp, 0x1cu32); cpu.esp = v; }
  pc = 0x11168cb8; continue;
 }
 0x11168cb8 => {
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11168cbc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11168cbc); }
 let mut pc: u32 = 0x11168cbc;
 loop { match pc {
 0x11168cbc => {
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x30u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf80(0x18u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x6u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, 0x7fff0000u32); }
  if cpu.zf { pc = 0x11168cde; continue; }
  pc = 0x11168cd4; continue;
 }
 0x11168cd4 => {
  cpu.push(0x11168cd9); f_11168ab6(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x30u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11168cde => {
  { let v = cpu.rf80(0x0u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.rf80(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.r32(0x4u32.wrapping_add(cpu.esp))); cpu.eax = v; }
  if cpu.zf { pc = 0x11168d67; continue; }
  pc = 0x11168cee; continue;
 }
 0x11168cee => {
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf80(0x0u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v: u32 = cpu.edx | 0x2u32; cpu.edx = v; }
  { let v = cpu.fpu_control; cpu.w16(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax | 0x33fu32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { cpu.fpu_control = cpu.r16(0x28u32.wrapping_add(cpu.esp)); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x7fffu32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x7fbeu32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x11168d39; continue; }
  pc = 0x11168d21; continue;
 }
 0x11168d21 => {
  { let v: u32 = cpu.edx | 0x1u32; cpu.edx = v; }
  { let v = cpu.st(0) * cpu.rf64(0x11184154u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf80(0x18u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0) * cpu.rf64(0x11184154u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x11168d59; continue;
 }
 0x11168d39 => {
  { let v = cpu.fpu_control; cpu.w16(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax | 0x300u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { cpu.fpu_control = cpu.r16(0x28u32.wrapping_add(cpu.esp)); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.st(0) * cpu.rf64(0x11184154u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x11168d59; continue;
 }
 0x11168d59 => {
  { cpu.fpu_control = cpu.r16(0x24u32.wrapping_add(cpu.esp)); }
  cpu.push(0x11168d62); f_11168ab6(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x30u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11168d67 => {
  { cpu.fprem(); }
  { let v: u32 = cpu.add32(cpu.esp, 0x30u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11169044(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11169044); }
 let mut pc: u32 = 0x11169044;
 loop { match pc {
 0x11169044 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.r32(0x4u32.wrapping_add(cpu.eax)), 0x6u32); }
  if !cpu.zf { pc = 0x111690e4; continue; }
  pc = 0x11169062; continue;
 }
 0x11169062 => {
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  pc = 0x11169077; continue;
 }
 0x11169077 => {
  { cpu.sub32(cpu.esi, 0xffffffffu32); }
  if cpu.zf { pc = 0x111690dd; continue; }
  pc = 0x1116907c; continue;
 }
 0x1116907c => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(2)); cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4))), 0x0u32); }
  if cpu.zf { pc = 0x111690cb; continue; }
  pc = 0x11169086; continue;
 }
 0x11169086 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebx); cpu.ebp = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.push(0x1116908f); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x111690cb; continue; }
  pc = 0x11169098; continue;
 }
 0x11169098 => {
  if cpu.sf { pc = 0x111690d6; continue; }
  pc = 0x1116909a; continue;
 }
 0x1116909a => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x111690a3); f_111616a4(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebx); cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x111690b0); f_111616e6(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(2)); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  cpu.push(0x111690c1); f_1116177a(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebx), v); }
  let t = cpu.r32(0x8u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.push(0x111690cb); cpu.call(t);
  pc = 0x111690cb; continue;
 }
 0x111690cb => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(2)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.esi = v; }
  pc = 0x11169077; continue;
 }
 0x111690d6 => {
  { let v: u32 = 0x0u32; cpu.eax = v; }
  pc = 0x111690f9; continue;
 }
 0x111690dd => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x111690f9; continue;
 }
 0x111690e4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebx); cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x111690f0); f_111616e6(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x111690f9; continue;
 }
 0x111690f9 => {
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116911c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116911c); }
 let mut pc: u32 = 0x1116911c;
 loop { match pc {
 0x1116911c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x111781b8u32; cpu.push(v); }
  { let v = 0x11169044u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x1cu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.r32(0x11186f0cu32), cpu.edi); }
  if !cpu.zf { pc = 0x11169192; continue; }
  pc = 0x1116914c; continue;
 }
 0x1116914c => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x111781b4u32; cpu.push(v); }
  { let v: u32 = 0x100u32; cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0x111750dcu32); cpu.push(0x11169164); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11169170; continue; }
  pc = 0x11169168; continue;
 }
 0x11169168 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x11186f0cu32, v); }
  pc = 0x11169192; continue;
 }
 0x11169170 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x111781b0u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0x111750d8u32); cpu.push(0x11169180); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x111692aa; continue; }
  pc = 0x11169188; continue;
 }
 0x11169188 => {
  { let v: u32 = 0x2u32; cpu.w32(0x11186f0cu32, v); }
  pc = 0x11169192; continue;
 }
 0x11169192 => {
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.ebp)), cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x111691a7; continue; }
  pc = 0x11169197; continue;
 }
 0x11169197 => {
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x111691a2); f_1116e160(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  pc = 0x111691a7; continue;
 }
 0x111691a7 => {
  { let v: u32 = cpu.r32(0x11186f0cu32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x111691ce; continue; }
  pc = 0x111691b1; continue;
 }
 0x111691b1 => {
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x111750d8u32); cpu.push(0x111691c9); cpu.call(t);
  pc = 0x111692ac; continue;
 }
 0x111691ce => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x111692aa; continue; }
  pc = 0x111691d7; continue;
 }
 0x111691d7 => {
  { cpu.sub32(cpu.r32(0x20u32.wrapping_add(cpu.ebp)), cpu.edi); }
  if !cpu.zf { pc = 0x111691e4; continue; }
  pc = 0x111691dc; continue;
 }
 0x111691dc => {
  { let v: u32 = cpu.r32(0x11186df8u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.ebp), v); }
  pc = 0x111691e4; continue;
 }
 0x111691e4 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x8u32; cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x111750d4u32); cpu.push(0x11169201); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if cpu.zf { pc = 0x111692aa; continue; }
  pc = 0x1116920e; continue;
 }
 0x1116920e => {
  { let v: u32 = cpu.edi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.ebx.wrapping_mul(1)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x3u32); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) & 0xfcu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.push(0x1116921e); f_1116cab0(cpu);
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116923f; continue;
 }
 0x1116923f => {
  { cpu.sub32(cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)), cpu.edi); }
  if cpu.zf { pc = 0x111692aa; continue; }
  pc = 0x11169244; continue;
 }
 0x11169244 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x111750d4u32); cpu.push(0x11169259); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x111692aa; continue; }
  pc = 0x1116925d; continue;
 }
 0x1116925d => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x111750dcu32); cpu.push(0x1116926f); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.esi, cpu.edi); }
  if cpu.zf { pc = 0x111692aa; continue; }
  pc = 0x11169278; continue;
 }
 0x11169278 => {
  { cpu.and8(cpu.r8(0xdu32.wrapping_add(cpu.ebp)), 0x4u8); }
  if cpu.zf { pc = 0x111692be; continue; }
  pc = 0x1116927e; continue;
 }
 0x1116927e => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.ebp)), cpu.edi); }
  if cpu.zf { pc = 0x11169339; continue; }
  pc = 0x11169287; continue;
 }
 0x11169287 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x1cu32.wrapping_add(cpu.ebp))); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x111692aa; continue; }
  pc = 0x1116928c; continue;
 }
 0x1116928c => {
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x111750dcu32); cpu.push(0x111692a2); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x11169339; continue; }
  pc = 0x111692aa; continue;
 }
 0x111692aa => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x111692ac; continue;
 }
 0x111692ac => {
  { let v: u32 = 0xffffffc8u32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x111692be => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x3u32); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) & 0xfcu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.push(0x111692d2); f_1116cab0(cpu);
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esp; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x111692f2; continue;
 }
 0x111692f2 => {
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if cpu.zf { pc = 0x111692aa; continue; }
  pc = 0x111692f6; continue;
 }
 0x111692f6 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x111750dcu32); cpu.push(0x1116930a); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x111692aa; continue; }
  pc = 0x1116930e; continue;
 }
 0x1116930e => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.ebp)), cpu.edi); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.zf { pc = 0x11169319; continue; }
  pc = 0x11169315; continue;
 }
 0x11169315 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  pc = 0x1116931f; continue;
 }
 0x11169319 => {
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  pc = 0x1116931f; continue;
 }
 0x1116931f => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x220u32; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x111750d0u32); cpu.push(0x1116932f); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.edi); }
  if cpu.zf { pc = 0x111692aa; continue; }
  pc = 0x11169339; continue;
 }
 0x11169339 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x111692ac; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116922c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116922c); }
 let mut pc: u32 = 0x1116922c;
 loop { match pc {
 0x1116922c => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11169230(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11169230); }
 let mut pc: u32 = 0x11169230;
 loop { match pc {
 0x11169230 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.esp = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)), cpu.edi); }
  if cpu.zf { pc = 0x111692aa; continue; }
  pc = 0x11169244; continue;
 }
 0x11169244 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x111750d4u32); cpu.push(0x11169259); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x111692aa; continue; }
  pc = 0x1116925d; continue;
 }
 0x1116925d => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x111750dcu32); cpu.push(0x1116926f); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.esi, cpu.edi); }
  if cpu.zf { pc = 0x111692aa; continue; }
  pc = 0x11169278; continue;
 }
 0x11169278 => {
  { cpu.and8(cpu.r8(0xdu32.wrapping_add(cpu.ebp)), 0x4u8); }
  if cpu.zf { pc = 0x111692be; continue; }
  pc = 0x1116927e; continue;
 }
 0x1116927e => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.ebp)), cpu.edi); }
  if cpu.zf { pc = 0x11169339; continue; }
  pc = 0x11169287; continue;
 }
 0x11169287 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x1cu32.wrapping_add(cpu.ebp))); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x111692aa; continue; }
  pc = 0x1116928c; continue;
 }
 0x1116928c => {
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x111750dcu32); cpu.push(0x111692a2); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x11169339; continue; }
  pc = 0x111692aa; continue;
 }
 0x111692aa => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x111692ac; continue;
 }
 0x111692ac => {
  { let v: u32 = 0xffffffc8u32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x111692be => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x3u32); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) & 0xfcu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.push(0x111692d2); f_1116cab0(cpu);
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esp; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x111692f2; continue;
 }
 0x111692f2 => {
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if cpu.zf { pc = 0x111692aa; continue; }
  pc = 0x111692f6; continue;
 }
 0x111692f6 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x111750dcu32); cpu.push(0x1116930a); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x111692aa; continue; }
  pc = 0x1116930e; continue;
 }
 0x1116930e => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.ebp)), cpu.edi); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.zf { pc = 0x11169319; continue; }
  pc = 0x11169315; continue;
 }
 0x11169315 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  pc = 0x1116931f; continue;
 }
 0x11169319 => {
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  pc = 0x1116931f; continue;
 }
 0x1116931f => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x220u32; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x111750d0u32); cpu.push(0x1116932f); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.edi); }
  if cpu.zf { pc = 0x111692aa; continue; }
  pc = 0x11169339; continue;
 }
 0x11169339 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x111692ac; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111692e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111692e0); }
 let mut pc: u32 = 0x111692e0;
 loop { match pc {
 0x111692e0 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111692e4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111692e4); }
 let mut pc: u32 = 0x111692e4;
 loop { match pc {
 0x111692aa => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x111692ac; continue;
 }
 0x111692ac => {
  { let v: u32 = 0xffffffc8u32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x111692e4 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.esp = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if cpu.zf { pc = 0x111692aa; continue; }
  pc = 0x111692f6; continue;
 }
 0x111692f6 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x111750dcu32); cpu.push(0x1116930a); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x111692aa; continue; }
  pc = 0x1116930e; continue;
 }
 0x1116930e => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.ebp)), cpu.edi); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.zf { pc = 0x11169319; continue; }
  pc = 0x11169315; continue;
 }
 0x11169315 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  pc = 0x1116931f; continue;
 }
 0x11169319 => {
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  pc = 0x1116931f; continue;
 }
 0x1116931f => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x220u32; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x111750d0u32); cpu.push(0x1116932f); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.edi); }
  if cpu.zf { pc = 0x111692aa; continue; }
  pc = 0x11169339; continue;
 }
 0x11169339 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x111692ac; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11169340(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11169340); }
 let mut pc: u32 = 0x11169340;
 loop { match pc {
 0x11169340 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x11169362; continue; }
  pc = 0x1116934a; continue;
 }
 0x1116934a => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v = cpu.ecx; cpu.div32(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.div32(v); }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  pc = 0x111693a3; continue;
 }
 0x11169362 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  pc = 0x11169370; continue;
 }
 0x11169370 => {
  { let v: u32 = cpu.shr32(cpu.ecx, 1u32); cpu.ecx = v; }
  { let v: u32 = cpu.rcr32(cpu.ebx, 1u32); cpu.ebx = v; }
  { let v: u32 = cpu.shr32(cpu.edx, 1u32); cpu.edx = v; }
  { let v: u32 = cpu.rcr32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.ecx, cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { pc = 0x11169370; continue; }
  pc = 0x1116937c; continue;
 }
 0x1116937c => {
  { let v = cpu.ebx; cpu.div32(v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.mul32(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.mul32(v); }
  { let v: u32 = cpu.add32(cpu.edx, cpu.ecx); cpu.edx = v; }
  if cpu.cf { pc = 0x1116939e; continue; }
  pc = 0x11169390; continue;
 }
 0x11169390 => {
  { cpu.sub32(cpu.edx, cpu.r32(0x10u32.wrapping_add(cpu.esp))); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1116939e; continue; }
  pc = 0x11169396; continue;
 }
 0x11169396 => {
  if cpu.cf { pc = 0x1116939f; continue; }
  pc = 0x11169398; continue;
 }
 0x11169398 => {
  { cpu.sub32(cpu.eax, cpu.r32(0xcu32.wrapping_add(cpu.esp))); }
  if (cpu.cf || cpu.zf) { pc = 0x1116939f; continue; }
  pc = 0x1116939e; continue;
 }
 0x1116939e => {
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  pc = 0x1116939f; continue;
 }
 0x1116939f => {
  { let v: u32 = cpu.xor32(cpu.edx, cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x111693a3; continue;
 }
 0x111693a3 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111693b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111693b0); }
 let mut pc: u32 = 0x111693b0;
 loop { match pc {
 0x111693b0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x111693d1; continue; }
  pc = 0x111693b9; continue;
 }
 0x111693b9 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v = cpu.ecx; cpu.div32(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.div32(v); }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.xor32(cpu.edx, cpu.edx); cpu.edx = v; }
  pc = 0x11169421; continue;
 }
 0x111693d1 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  pc = 0x111693df; continue;
 }
 0x111693df => {
  { let v: u32 = cpu.shr32(cpu.ecx, 1u32); cpu.ecx = v; }
  { let v: u32 = cpu.rcr32(cpu.ebx, 1u32); cpu.ebx = v; }
  { let v: u32 = cpu.shr32(cpu.edx, 1u32); cpu.edx = v; }
  { let v: u32 = cpu.rcr32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.ecx, cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { pc = 0x111693df; continue; }
  pc = 0x111693eb; continue;
 }
 0x111693eb => {
  { let v = cpu.ebx; cpu.div32(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.mul32(v); }
  { let a = cpu.ecx; let b = cpu.eax; { let v: u32 = b; cpu.ecx = v; } { let v: u32 = a; cpu.eax = v; } }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.mul32(v); }
  { let v: u32 = cpu.add32(cpu.edx, cpu.ecx); cpu.edx = v; }
  if cpu.cf { pc = 0x1116940a; continue; }
  pc = 0x111693fc; continue;
 }
 0x111693fc => {
  { cpu.sub32(cpu.edx, cpu.r32(0xcu32.wrapping_add(cpu.esp))); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1116940a; continue; }
  pc = 0x11169402; continue;
 }
 0x11169402 => {
  if cpu.cf { pc = 0x11169412; continue; }
  pc = 0x11169404; continue;
 }
 0x11169404 => {
  { cpu.sub32(cpu.eax, cpu.r32(0x8u32.wrapping_add(cpu.esp))); }
  if (cpu.cf || cpu.zf) { pc = 0x11169412; continue; }
  pc = 0x1116940a; continue;
 }
 0x1116940a => {
  { let v: u32 = cpu.sub32(cpu.eax, cpu.r32(0x10u32.wrapping_add(cpu.esp))); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.edx, cpu.r32(0x14u32.wrapping_add(cpu.esp))); cpu.edx = v; }
  pc = 0x11169412; continue;
 }
 0x11169412 => {
  { let v: u32 = cpu.sub32(cpu.eax, cpu.r32(0x8u32.wrapping_add(cpu.esp))); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.edx, cpu.r32(0xcu32.wrapping_add(cpu.esp))); cpu.edx = v; }
  { let v: u32 = cpu.neg32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.edx, 0x0u32); cpu.edx = v; }
  pc = 0x11169421; continue;
 }
 0x11169421 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11169441(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11169441); }
 let mut pc: u32 = 0x11169441;
 loop { match pc {
 0x111644c8 => {
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11169441 => {
  { let v: u8 = 0xfeu8; cpu.w8(0xffffff70u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = ((cpu.ecx >> 8) as u8) ^ ((cpu.ecx >> 8) as u8); cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  { cpu.fpush(std::f64::consts::LOG2_E); }
  { let v = cpu.st(1) * cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  cpu.push(0x11169453); f_1116958e(cpu);
  { cpu.fpush(1.0); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { cpu.and8(cpu.r8(0xffffff61u32.wrapping_add(cpu.ebp)), 0x1u8); }
  if cpu.zf { pc = 0x11169474; continue; }
  pc = 0x11169460; continue;
 }
 0x11169460 => {
  { cpu.fpush(1.0); }
  { cpu.sub32(cpu.r32(0x11186d34u32), 0x1u32); }
  if cpu.zf { pc = 0x1116946f; continue; }
  pc = 0x1116946b; continue;
 }
 0x1116946b => {
  { let v = cpu.st(0) / cpu.st(1); cpu.set_st(1, v); cpu.fpop(); }
  pc = 0x11169474; continue;
 }
 0x1116946f => {
  cpu.push(0x11169474); f_11168aa1(cpu);
  pc = 0x11169474; continue;
 }
 0x11169474 => {
  { cpu.and8((cpu.edx as u8), 0x40u8); }
  if !cpu.zf { pc = 0x1116947b; continue; }
  pc = 0x11169479; continue;
 }
 0x11169479 => {
  { cpu.fscale(); }
  pc = 0x1116947b; continue;
 }
 0x1116947b => {
  { let v: u8 = cpu.or8(((cpu.ecx >> 8) as u8), ((cpu.ecx >> 8) as u8)); cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  if cpu.zf { pc = 0x11169481; continue; }
  pc = 0x1116947f; continue;
 }
 0x1116947f => {
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  pc = 0x11169481; continue;
 }
 0x11169481 => {
  pc = 0x111644c8; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11169581(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11169581); }
 let mut pc: u32 = 0x11169581;
 loop { match pc {
 0x111644d6 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { cpu.fpush(0.0); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11169534 => {
  pc = 0x111644d6; continue;
 }
 0x11169581 => {
  { let v: u8 = cpu.or8((cpu.ecx as u8), (cpu.ecx as u8)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  if !cpu.zf { pc = 0x11169534; continue; }
  pc = 0x11169585; continue;
 }
 0x11169585 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf80(0x11184280u32); cpu.fpush(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116958e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116958e); }
 let mut pc: u32 = 0x1116958e;
 loop { match pc {
 0x111644d6 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { cpu.fpush(0.0); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11169540 => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let a = cpu.st(0); cpu.fcom(a, 0.0); }
  {  }
  { let v = cpu.fstatus(); cpu.w16(0xffffff60u32.wrapping_add(cpu.ebp), v); }
  {  }
  { cpu.and8(cpu.r8(0xffffff61u32.wrapping_add(cpu.ebp)), 0x1u8); }
  if !cpu.zf { pc = 0x11169563; continue; }
  pc = 0x11169554; continue;
 }
 0x11169554 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf80(0x11184280u32); cpu.fpush(v); }
  { let v: u8 = cpu.or8(((cpu.ecx >> 8) as u8), ((cpu.ecx >> 8) as u8)); cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  if cpu.zf { pc = 0x11169562; continue; }
  pc = 0x11169560; continue;
 }
 0x11169560 => {
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  pc = 0x11169562; continue;
 }
 0x11169562 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11169563 => {
  { let v: u8 = 0x4u8; cpu.w8(0xffffff70u32.wrapping_add(cpu.ebp), v); }
  pc = 0x111644d6; continue;
 }
 0x1116958e => {
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0).abs(); cpu.set_st(0, v); }
  { let v = cpu.rf80(0x1118429eu32); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.fcom(a, b); cpu.fpop(); cpu.fpop();  }
  {  }
  { let v = cpu.fstatus(); cpu.w16(0xffffff60u32.wrapping_add(cpu.ebp), v); }
  {  }
  { cpu.and8(cpu.r8(0xffffff61u32.wrapping_add(cpu.ebp)), 0x41u8); }
  if !cpu.zf { pc = 0x11169540; continue; }
  pc = 0x111695ab; continue;
 }
 0x111695ab => {
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.round(cpu.st(0)); cpu.set_st(0, v); }
  { let a = cpu.st(0); cpu.fcom(a, 0.0); }
  {  }
  { let v = cpu.fstatus(); cpu.w16(0xffffff60u32.wrapping_add(cpu.ebp), v); }
  {  }
  { let v: u8 = cpu.r8(0xffffff61u32.wrapping_add(cpu.ebp)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0) - cpu.st(1); cpu.set_st(0, v); }
  { let a = cpu.st(0); cpu.fcom(a, 0.0); }
  {  }
  { let v = cpu.fstatus(); cpu.w16(0xffffff60u32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.st(0).abs(); cpu.set_st(0, v); }
  { let v = 2f64.powf(cpu.st(0)) - 1.0; cpu.set_st(0, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11169637(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11169637); }
 let mut pc: u32 = 0x11169637;
 loop { match pc {
 0x11169637 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x111751b0u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if !cpu.cf { pc = 0x11169654; continue; }
  pc = 0x11169652; continue;
 }
 0x11169652 => {
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  pc = 0x11169654; continue;
 }
 0x11169654 => {
  { let v = cpu.st(0); cpu.wf64(0xfffffff8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u32 = 0x7ff00000u32; cpu.eax = v; }
  { let v: u32 = 0xfff00000u32; cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.ebp)), cpu.eax); }
  if !cpu.zf { pc = 0x1116969a; continue; }
  pc = 0x11169666; continue;
 }
 0x11169666 => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), cpu.edx); }
  if !cpu.zf { pc = 0x111696c2; continue; }
  pc = 0x1116966b; continue;
 }
 0x1116966b => {
  { let v = cpu.rf64(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x11175488u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if (!cpu.cf && !cpu.zf) { pc = 0x111696de; continue; }
  pc = 0x11169679; continue;
 }
 0x11169679 => {
  { let v = cpu.rf64(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x11175488u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if cpu.cf { pc = 0x111696f4; continue; }
  pc = 0x11169687; continue;
 }
 0x11169687 => {
  { let v = cpu.rf64(0x11183cf8u32); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  pc = 0x11169762; continue;
 }
 0x1116969a => {
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.ebp)), cpu.ecx); }
  if !cpu.zf { pc = 0x111696c2; continue; }
  pc = 0x1116969f; continue;
 }
 0x1116969f => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), cpu.edx); }
  if !cpu.zf { pc = 0x111696c2; continue; }
  pc = 0x111696a4; continue;
 }
 0x111696a4 => {
  { let v = cpu.rf64(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x11175488u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if (!cpu.cf && !cpu.zf) { pc = 0x111696f4; continue; }
  pc = 0x111696b2; continue;
 }
 0x111696b2 => {
  { let v = cpu.rf64(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x11175488u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if !cpu.cf { pc = 0x11169687; continue; }
  pc = 0x111696c0; continue;
 }
 0x111696c0 => {
  pc = 0x111696de; continue;
 }
 0x111696c2 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), cpu.eax); }
  if !cpu.zf { pc = 0x111696f8; continue; }
  pc = 0x111696c7; continue;
 }
 0x111696c7 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), cpu.edx); }
  if !cpu.zf { pc = 0x11169762; continue; }
  pc = 0x111696d0; continue;
 }
 0x111696d0 => {
  { let v = cpu.rf64(0x10u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x111751b0u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if (cpu.cf || cpu.zf) { pc = 0x111696e6; continue; }
  pc = 0x111696de; continue;
 }
 0x111696de => {
  { let v = cpu.rf64(0x11183cf0u32); cpu.fpush(v); }
  pc = 0x1116975d; continue;
 }
 0x111696e6 => {
  { let v = cpu.rf64(0x10u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x111751b0u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if !cpu.cf { pc = 0x1116975b; continue; }
  pc = 0x111696f4; continue;
 }
 0x111696f4 => {
  { cpu.fpush(0.0); }
  pc = 0x1116975d; continue;
 }
 0x111696f8 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), cpu.ecx); }
  if !cpu.zf { pc = 0x11169762; continue; }
  pc = 0x111696fd; continue;
 }
 0x111696fd => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), cpu.edx); }
  if !cpu.zf { pc = 0x11169762; continue; }
  pc = 0x11169702; continue;
 }
 0x11169702 => {
  { let v = cpu.rf64(0x10u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1116970f); f_11169767(cpu);
  { let v = cpu.rf64(0x10u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x111751b0u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if (cpu.cf || cpu.zf) { pc = 0x11169736; continue; }
  pc = 0x11169721; continue;
 }
 0x11169721 => {
  { let v = cpu.rf64(0x11183cf0u32); cpu.fpush(v); }
  { cpu.sub32(cpu.ecx, 0x1u32); }
  if !cpu.zf { pc = 0x1116972e; continue; }
  pc = 0x1116972c; continue;
 }
 0x1116972c => {
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  pc = 0x1116972e; continue;
 }
 0x1116972e => {
  { let v = cpu.st(0); cpu.wf64(0x10u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf64(0x10u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  pc = 0x1116975d; continue;
 }
 0x11169736 => {
  { let v = cpu.rf64(0x10u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x111751b0u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if !cpu.cf { pc = 0x1116975b; continue; }
  pc = 0x11169744; continue;
 }
 0x11169744 => {
  { cpu.sub32(cpu.ecx, 0x1u32); }
  if !cpu.zf { pc = 0x11169751; continue; }
  pc = 0x11169749; continue;
 }
 0x11169749 => {
  { let v = cpu.rf64(0x11183d10u32); cpu.fpush(v); }
  pc = 0x11169753; continue;
 }
 0x11169751 => {
  { cpu.fpush(0.0); }
  pc = 0x11169753; continue;
 }
 0x11169753 => {
  { let v = cpu.st(0); cpu.wf64(0x10u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf64(0x10u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  pc = 0x1116975d; continue;
 }
 0x1116975b => {
  { cpu.fpush(1.0); }
  pc = 0x1116975d; continue;
 }
 0x1116975d => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  pc = 0x11169762; continue;
 }
 0x11169762 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11169767(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11169767); }
 let mut pc: u32 = 0x11169767;
 loop { match pc {
 0x11169767 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11169779); f_1116110d(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and8((cpu.eax as u8), 0x90u8); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x111697c8; continue; }
  pc = 0x1116977f; continue;
 }
 0x1116977f => {
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1116978c); f_1116a3d7(cpu);
  { let v = cpu.st(0); cpu.wf64(0xfffffff8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf64(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if !cpu.zf { pc = 0x111697c8; continue; }
  pc = 0x1116979c; continue;
 }
 0x1116979c => {
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(0) / cpu.rf64(0x11176330u32); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf64(0x8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x111697b5); f_1116a3d7(cpu);
  { let a = cpu.st(0); let b = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if !cpu.zf { pc = 0x111697c3; continue; }
  pc = 0x111697bf; continue;
 }
 0x111697bf => {
  { let v = 0x2u32; cpu.push(v); }
  pc = 0x111697c5; continue;
 }
 0x111697c3 => {
  { let v = 0x1u32; cpu.push(v); }
  pc = 0x111697c5; continue;
 }
 0x111697c5 => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x111697c8 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111697cc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111697cc); }
 let mut pc: u32 = 0x111697cc;
 loop { match pc {
 0x111697cc => {
  { let v: u32 = cpu.r32(0x11186f14u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x111697e4; continue; }
  pc = 0x111697d5; continue;
 }
 0x111697d5 => {
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.push(v); }
  let t = cpu.eax; cpu.push(0x111697db); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x111697e4; continue; }
  pc = 0x111697e0; continue;
 }
 0x111697e0 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x111697e4 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111697e7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111697e7); }
 let mut pc: u32 = 0x111697e7;
 loop { match pc {
 0x111697e7 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esp)), cpu.eax); }
  { let v = 0x1000u32; cpu.push(v); }
  { let v: u8 = (cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111750e4u32); cpu.push(0x111697fe); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.eax; cpu.w32(0x1118869cu32, v); }
  if cpu.zf { pc = 0x1116981c; continue; }
  pc = 0x11169807; continue;
 }
 0x11169807 => {
  cpu.push(0x1116980c); f_11169898(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1116981f; continue; }
  pc = 0x11169810; continue;
 }
 0x11169810 => {
  { let v = cpu.r32(0x1118869cu32); cpu.push(v); }
  let t = cpu.r32(0x111750e0u32); cpu.push(0x1116981c); cpu.call(t);
  pc = 0x1116981c; continue;
 }
 0x1116981c => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116981f => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11169823(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11169823); }
 let mut pc: u32 = 0x11169823;
 loop { match pc {
 0x11169823 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0x11188694u32), cpu.ebx); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11175094u32); cpu.ebp = v; }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11169879; continue; }
  pc = 0x11169835; continue;
 }
 0x11169835 => {
  { let v: u32 = cpu.r32(0x11188698u32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11175074u32); cpu.edi = v; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.eax); cpu.esi = v; }
  pc = 0x11169845; continue;
 }
 0x11169845 => {
  { let v = 0x4000u32; cpu.push(v); }
  { let v = 0x100000u32; cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.push(v); }
  let t = cpu.edi; cpu.push(0x11169853); cpu.call(t);
  { let v = 0x8000u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.push(v); }
  let t = cpu.edi; cpu.push(0x1116985e); cpu.call(t);
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x1118869cu32); cpu.push(v); }
  let t = cpu.ebp; cpu.push(0x1116986b); cpu.call(t);
  { let v: u32 = cpu.esi.wrapping_add(0x14u32); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.r32(0x11188694u32)); }
  if (cpu.sf != cpu.of) { pc = 0x11169845; continue; }
  pc = 0x11169877; continue;
 }
 0x11169877 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x11169879; continue;
 }
 0x11169879 => {
  { let v = cpu.r32(0x11188698u32); cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x1118869cu32); cpu.push(v); }
  let t = cpu.ebp; cpu.push(0x11169889); cpu.call(t);
  { let v = cpu.r32(0x1118869cu32); cpu.push(v); }
  let t = cpu.r32(0x111750e0u32); cpu.push(0x11169895); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11169898(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11169898); }
 let mut pc: u32 = 0x11169898;
 loop { match pc {
 0x11169898 => {
  { let v = 0x140u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x1118869cu32); cpu.push(v); }
  let t = cpu.r32(0x11175090u32); cpu.push(0x111698ab); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.eax; cpu.w32(0x11188698u32, v); }
  if !cpu.zf { pc = 0x111698b5; continue; }
  pc = 0x111698b4; continue;
 }
 0x111698b4 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x111698b5 => {
  { let v: u32 = cpu.r32(0x11188690u32) & 0x0u32; cpu.w32(0x11188690u32, v); }
  { let v: u32 = cpu.and32(cpu.r32(0x11188694u32), 0x0u32); cpu.w32(0x11188694u32, v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x1118868cu32, v); }
  { let v: u32 = 0x10u32; cpu.w32(0x11188684u32, v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111698d6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111698d6); }
 let mut pc: u32 = 0x111698d6;
 loop { match pc {
 0x111698d6 => {
  { let v: u32 = cpu.r32(0x11188694u32); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11188698u32); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.ecx = v; }
  pc = 0x111698e6; continue;
 }
 0x111698e6 => {
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.cf { pc = 0x111698fe; continue; }
  pc = 0x111698ea; continue;
 }
 0x111698ea => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.r32(0xcu32.wrapping_add(cpu.eax))); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0x100000u32); }
  if cpu.cf { pc = 0x11169900; continue; }
  pc = 0x111698f9; continue;
 }
 0x111698f9 => {
  { let v: u32 = cpu.eax.wrapping_add(0x14u32); cpu.eax = v; }
  pc = 0x111698e6; continue;
 }
 0x111698fe => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x11169900; continue;
 }
 0x11169900 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11169901(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11169901); }
 let mut pc: u32 = 0x11169901;
 loop { match pc {
 0x11169901 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.r32(0xcu32.wrapping_add(cpu.ecx))); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.edx)); cpu.ebx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0xfffffffcu32); cpu.edx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.shr32(cpu.esi, 15u32); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.imul2_32(cpu.ecx, 0x204u32); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x144u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(1))); cpu.ecx = v; }
  { cpu.and8((cpu.ecx as u8), 0x1u8); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x111699c7; continue; }
  pc = 0x11169948; continue;
 }
 0x11169948 => {
  { let v: u32 = cpu.sar32(cpu.ecx, 4u32); cpu.ecx = v; }
  { let v = 0x3fu32; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.ecx, cpu.edi); }
  if (cpu.cf || cpu.zf) { pc = 0x11169959; continue; }
  pc = 0x11169956; continue;
 }
 0x11169956 => {
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x11169959; continue;
 }
 0x11169959 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(1))); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x8u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(1)))); }
  if !cpu.zf { pc = 0x111699ab; continue; }
  pc = 0x11169963; continue;
 }
 0x11169963 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x20u32); }
  if !cpu.cf { pc = 0x11169987; continue; }
  pc = 0x1116996b; continue;
 }
 0x1116996b => {
  { let v: u32 = 0x80000000u32; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.edi, (cpu.ecx & 0xff)); cpu.edi = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = !cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))) & cpu.edi; cpu.w32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4)), v); }
  { let v: u8 = cpu.dec8(cpu.r8(0x0u32.wrapping_add(cpu.ecx))); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  if !cpu.zf { pc = 0x111699ab; continue; }
  pc = 0x11169980; continue;
 }
 0x11169980 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) & cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x111699ab; continue;
 }
 0x11169987 => {
  { let v: u32 = cpu.ecx.wrapping_add(0xffffffe0u32); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.edi, (cpu.ecx & 0xff)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = !cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.r32(0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))) & cpu.edi; cpu.w32(0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4)), v); }
  { let v: u8 = cpu.dec8(cpu.r8(0x0u32.wrapping_add(cpu.ecx))); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  if !cpu.zf { pc = 0x111699ab; continue; }
  pc = 0x111699a5; continue;
 }
 0x111699a5 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)) & cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  pc = 0x111699ab; continue;
 }
 0x111699ab => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(1))); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(1))); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(1))); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(1))); cpu.edi = v; }
  { let v: u32 = cpu.ebx.wrapping_add(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.ebx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x111699c7; continue;
 }
 0x111699c7 => {
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v: u32 = cpu.sar32(cpu.edi, 4u32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.edi, 0x3fu32); }
  if (cpu.cf || cpu.zf) { pc = 0x111699d5; continue; }
  pc = 0x111699d2; continue;
 }
 0x111699d2 => {
  { let v = 0x3fu32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x111699d5; continue;
 }
 0x111699d5 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x1u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x11169a84; continue; }
  pc = 0x111699e4; continue;
 }
 0x111699e4 => {
  { let v: u32 = cpu.edx.wrapping_sub(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 4u32); cpu.ecx = v; }
  { let v = 0x3fu32; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  { cpu.sub32(cpu.ecx, cpu.edx); }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  if (cpu.cf || cpu.zf) { pc = 0x11169a00; continue; }
  pc = 0x111699fb; continue;
 }
 0x111699fb => {
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  pc = 0x11169a00; continue;
 }
 0x11169a00 => {
  { let v: u32 = cpu.ebx.wrapping_add(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.sar32(cpu.edi, 4u32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.edx); }
  if (cpu.cf || cpu.zf) { pc = 0x11169a12; continue; }
  pc = 0x11169a10; continue;
 }
 0x11169a10 => {
  { let v: u32 = cpu.edx; cpu.edi = v; }
  pc = 0x11169a12; continue;
 }
 0x11169a12 => {
  { cpu.sub32(cpu.ecx, cpu.edi); }
  if cpu.zf { pc = 0x11169a81; continue; }
  pc = 0x11169a16; continue;
 }
 0x11169a16 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.r32(0x8u32.wrapping_add(cpu.ecx))); }
  if !cpu.zf { pc = 0x11169a69; continue; }
  pc = 0x11169a21; continue;
 }
 0x11169a21 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x20u32); }
  if !cpu.cf { pc = 0x11169a45; continue; }
  pc = 0x11169a29; continue;
 }
 0x11169a29 => {
  { let v: u32 = 0x80000000u32; cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.edx, (cpu.ecx & 0xff)); cpu.edx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = !cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))) & cpu.edx; cpu.w32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4)), v); }
  { let v: u8 = cpu.dec8(cpu.r8(0x0u32.wrapping_add(cpu.ecx))); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  if !cpu.zf { pc = 0x11169a69; continue; }
  pc = 0x11169a3e; continue;
 }
 0x11169a3e => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) & cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x11169a69; continue;
 }
 0x11169a45 => {
  { let v: u32 = cpu.ecx.wrapping_add(0xffffffe0u32); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.edx, (cpu.ecx & 0xff)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = !cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.r32(0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))) & cpu.edx; cpu.w32(0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4)), v); }
  { let v: u8 = cpu.dec8(cpu.r8(0x0u32.wrapping_add(cpu.ecx))); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  if !cpu.zf { pc = 0x11169a69; continue; }
  pc = 0x11169a63; continue;
 }
 0x11169a63 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)) & cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  pc = 0x11169a69; continue;
 }
 0x11169a69 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  pc = 0x11169a81; continue;
 }
 0x11169a81 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  pc = 0x11169a84; continue;
 }
 0x11169a84 => {
  { cpu.sub32(cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x11169a93; continue; }
  pc = 0x11169a8a; continue;
 }
 0x11169a8a => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), cpu.edi); }
  if cpu.zf { pc = 0x11169b1c; continue; }
  pc = 0x11169a93; continue;
 }
 0x11169a93 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edi.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edi.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x8u32.wrapping_add(cpu.edx))); }
  if !cpu.zf { pc = 0x11169b1c; continue; }
  pc = 0x11169ab9; continue;
 }
 0x11169ab9 => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub32(cpu.edi, 0x20u32); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xfu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.inc8((cpu.ecx as u8)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x4u32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  if !cpu.cf { pc = 0x11169af0; continue; }
  pc = 0x11169acb; continue;
 }
 0x11169acb => {
  { cpu.sub8(cpu.r8(0xfu32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x11169adf; continue; }
  pc = 0x11169ad1; continue;
 }
 0x11169ad1 => {
  { let v: u32 = 0x80000000u32; cpu.ebx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.ebx, (cpu.ecx & 0xff)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x11169adf; continue;
 }
 0x11169adf => {
  { let v: u32 = 0x80000000u32; cpu.ebx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.ebx, (cpu.ecx & 0xff)); cpu.ebx = v; }
  { let v: u32 = 0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), cpu.ebx); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x11169b19; continue;
 }
 0x11169af0 => {
  { cpu.sub8(cpu.r8(0xfu32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x11169b06; continue; }
  pc = 0x11169af6; continue;
 }
 0x11169af6 => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.ebx = v; }
  { let v: u32 = cpu.shr32(cpu.ebx, (cpu.ecx & 0xff)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)) | cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  pc = 0x11169b06; continue;
 }
 0x11169b06 => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.edi, (cpu.ecx & 0xff)); cpu.edi = v; }
  { let v: u32 = 0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), cpu.edi); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x11169b19; continue;
 }
 0x11169b19 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  pc = 0x11169b1c; continue;
 }
 0x11169b1c => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(1)), v); }
  { let v: u32 = cpu.dec32(cpu.r32(0x0u32.wrapping_add(cpu.eax))); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if !cpu.zf { pc = 0x11169c27; continue; }
  pc = 0x11169b2d; continue;
 }
 0x11169b2d => {
  { let v: u32 = cpu.r32(0x11188690u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11169c19; continue; }
  pc = 0x11169b3a; continue;
 }
 0x11169b3a => {
  { let v: u32 = cpu.r32(0x11188688u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11175074u32); cpu.edi = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 15u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.r32(0xcu32.wrapping_add(cpu.eax))); cpu.ecx = v; }
  { let v: u32 = 0x8000u32; cpu.ebx = v; }
  { let v = 0x4000u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x11169b5a); cpu.call(t);
  { let v: u32 = cpu.r32(0x11188688u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11188690u32); cpu.eax = v; }
  { let v: u32 = 0x80000000u32; cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.edx, (cpu.ecx & 0xff)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)) | cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x11188690u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x11188688u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4))) & 0x0u32; cpu.w32(0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0x11188690u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u8 = cpu.dec8(cpu.r8(0x43u32.wrapping_add(cpu.eax))); cpu.w8(0x43u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x11188690u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.sub8(cpu.r8(0x43u32.wrapping_add(cpu.ecx)), 0x0u8); }
  if !cpu.zf { pc = 0x11169ba7; continue; }
  pc = 0x11169b9e; continue;
 }
 0x11169b9e => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)) & 0xfffffffeu32; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x11188690u32); cpu.eax = v; }
  pc = 0x11169ba7; continue;
 }
 0x11169ba7 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.eax)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x11169c19; continue; }
  pc = 0x11169bad; continue;
 }
 0x11169bad => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.push(v); }
  let t = cpu.edi; cpu.push(0x11169bb5); cpu.call(t);
  { let v: u32 = cpu.r32(0x11188690u32); cpu.eax = v; }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x1118869cu32); cpu.push(v); }
  let t = cpu.r32(0x11175094u32); cpu.push(0x11169bcb); cpu.call(t);
  { let v: u32 = cpu.r32(0x11188694u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x11188698u32); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11188690u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.eax); cpu.ecx = v; }
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(1)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11169bf4); f_11161c50(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0x11188694u32)); cpu.w32(0x11188694u32, v); }
  { cpu.sub32(cpu.eax, cpu.r32(0x11188690u32)); }
  if (cpu.cf || cpu.zf) { pc = 0x11169c0b; continue; }
  pc = 0x11169c08; continue;
 }
 0x11169c08 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x14u32); cpu.eax = v; }
  pc = 0x11169c0b; continue;
 }
 0x11169c0b => {
  { let v: u32 = cpu.r32(0x11188698u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1118868cu32, v); }
  pc = 0x11169c1c; continue;
 }
 0x11169c19 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x11169c1c; continue;
 }
 0x11169c1c => {
  { let v: u32 = cpu.eax; cpu.w32(0x11188690u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0x11188688u32, v); }
  pc = 0x11169c27; continue;
 }
 0x11169c27 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11169c2c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11169c2c); }
 let mut pc: u32 = 0x11169c2c;
 loop { match pc {
 0x11169c2c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x11188694u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x11188698u32); cpu.edx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x17u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0xfffffff0u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.sar32(cpu.ecx, 4u32); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x20u32); }
  if (cpu.sf == cpu.of) { pc = 0x11169c6c; continue; }
  pc = 0x11169c5e; continue;
 }
 0x11169c5e => {
  { let v: u32 = cpu.esi | 0xffffffffu32; cpu.esi = v; }
  { let v: u32 = cpu.shr32(cpu.esi, (cpu.ecx & 0xff)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11169c7c; continue;
 }
 0x11169c6c => {
  { let v: u32 = cpu.ecx.wrapping_add(0xffffffe0u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax | 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.shr32(cpu.eax, (cpu.ecx & 0xff)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11169c7c; continue;
 }
 0x11169c7c => {
  { let v: u32 = cpu.r32(0x1118868cu32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.edi); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  if !cpu.cf { pc = 0x11169ca3; continue; }
  pc = 0x11169c8a; continue;
 }
 0x11169c8a => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.ecx & cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.edi & cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.or32(cpu.ecx, cpu.edi); cpu.ecx = v; }
  if !cpu.zf { pc = 0x11169ca3; continue; }
  pc = 0x11169c98; continue;
 }
 0x11169c98 => {
  { let v: u32 = cpu.ebx.wrapping_add(0x14u32); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  if cpu.cf { pc = 0x11169c8a; continue; }
  pc = 0x11169ca3; continue;
 }
 0x11169ca3 => {
  { cpu.sub32(cpu.ebx, cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); }
  if !cpu.zf { pc = 0x11169d21; continue; }
  pc = 0x11169ca8; continue;
 }
 0x11169ca8 => {
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  pc = 0x11169caa; continue;
 }
 0x11169caa => {
  { cpu.sub32(cpu.ebx, cpu.eax); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  if !cpu.cf { pc = 0x11169cc6; continue; }
  pc = 0x11169cb1; continue;
 }
 0x11169cb1 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.ecx & cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.edi & cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.or32(cpu.ecx, cpu.edi); cpu.ecx = v; }
  if !cpu.zf { pc = 0x11169cc4; continue; }
  pc = 0x11169cbf; continue;
 }
 0x11169cbf => {
  { let v: u32 = cpu.ebx.wrapping_add(0x14u32); cpu.ebx = v; }
  pc = 0x11169caa; continue;
 }
 0x11169cc4 => {
  { cpu.sub32(cpu.ebx, cpu.eax); }
  pc = 0x11169cc6; continue;
 }
 0x11169cc6 => {
  if !cpu.zf { pc = 0x11169d21; continue; }
  pc = 0x11169cc8; continue;
 }
 0x11169cc8 => {
  { cpu.sub32(cpu.ebx, cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); }
  if !cpu.cf { pc = 0x11169cde; continue; }
  pc = 0x11169ccd; continue;
 }
 0x11169ccd => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebx)), 0x0u32); }
  if !cpu.zf { pc = 0x11169cdb; continue; }
  pc = 0x11169cd3; continue;
 }
 0x11169cd3 => {
  { let v: u32 = cpu.ebx.wrapping_add(0x14u32); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11169cc8; continue;
 }
 0x11169cdb => {
  { cpu.sub32(cpu.ebx, cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); }
  pc = 0x11169cde; continue;
 }
 0x11169cde => {
  if !cpu.zf { pc = 0x11169d06; continue; }
  pc = 0x11169ce0; continue;
 }
 0x11169ce0 => {
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  pc = 0x11169ce2; continue;
 }
 0x11169ce2 => {
  { cpu.sub32(cpu.ebx, cpu.eax); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  if !cpu.cf { pc = 0x11169cf6; continue; }
  pc = 0x11169ce9; continue;
 }
 0x11169ce9 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebx)), 0x0u32); }
  if !cpu.zf { pc = 0x11169cf4; continue; }
  pc = 0x11169cef; continue;
 }
 0x11169cef => {
  { let v: u32 = cpu.ebx.wrapping_add(0x14u32); cpu.ebx = v; }
  pc = 0x11169ce2; continue;
 }
 0x11169cf4 => {
  { cpu.sub32(cpu.ebx, cpu.eax); }
  pc = 0x11169cf6; continue;
 }
 0x11169cf6 => {
  if !cpu.zf { pc = 0x11169d06; continue; }
  pc = 0x11169cf8; continue;
 }
 0x11169cf8 => {
  cpu.push(0x11169cfd); f_11169f35(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x11169d1a; continue; }
  pc = 0x11169d06; continue;
 }
 0x11169d06 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11169d0c); f_11169fe6(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x11169d21; continue; }
  pc = 0x11169d1a; continue;
 }
 0x11169d1a => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x11169f30; continue;
 }
 0x11169d21 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x1118868cu32, v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0xffffffffu32); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x11169d48; continue; }
  pc = 0x11169d34; continue;
 }
 0x11169d34 => {
  { let v: u32 = cpu.r32(0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4))); cpu.edi = v; }
  { let v: u32 = cpu.ecx & cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.edi & cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.or32(cpu.ecx, cpu.edi); cpu.ecx = v; }
  if !cpu.zf { pc = 0x11169d7f; continue; }
  pc = 0x11169d48; continue;
 }
 0x11169d48 => {
  { let v: u32 = cpu.r32(0xc4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.edx & cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.esi & cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x44u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.or32(cpu.edx, cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  if !cpu.zf { pc = 0x11169d7c; continue; }
  pc = 0x11169d65; continue;
 }
 0x11169d65 => {
  { let v: u32 = cpu.r32(0x84u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx & cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.edi & cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edi = v; }
  { let v: u32 = cpu.or32(cpu.edx, cpu.edi); cpu.edx = v; }
  if cpu.zf { pc = 0x11169d65; continue; }
  pc = 0x11169d7c; continue;
 }
 0x11169d7c => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  pc = 0x11169d7f; continue;
 }
 0x11169d7f => {
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.imul2_32(cpu.ecx, 0x204u32); cpu.ecx = v; }
  { let v: u32 = 0x144u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, cpu.esi); cpu.ecx = v; }
  if !cpu.zf { pc = 0x11169da8; continue; }
  pc = 0x11169d9b; continue;
 }
 0x11169d9b => {
  { let v: u32 = cpu.r32(0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4))); cpu.ecx = v; }
  { let v = 0x20u32; cpu.push(v); }
  { let v: u32 = cpu.ecx & cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x11169da8; continue;
 }
 0x11169da8 => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x11169db1; continue; }
  pc = 0x11169dac; continue;
 }
 0x11169dac => {
  { let v: u32 = cpu.shl32(cpu.ecx, 1u32); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x11169da8; continue;
 }
 0x11169db1 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edi.wrapping_mul(8))); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp))); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.sar32(cpu.esi, 4u32); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x3fu32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11169dce; continue; }
  pc = 0x11169dcb; continue;
 }
 0x11169dcb => {
  { let v = 0x3fu32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x11169dce; continue;
 }
 0x11169dce => {
  { cpu.sub32(cpu.esi, cpu.edi); }
  if cpu.zf { pc = 0x11169ee3; continue; }
  pc = 0x11169dd6; continue;
 }
 0x11169dd6 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x8u32.wrapping_add(cpu.edx))); }
  if !cpu.zf { pc = 0x11169e3f; continue; }
  pc = 0x11169dde; continue;
 }
 0x11169dde => {
  { cpu.sub32(cpu.edi, 0x20u32); }
  if (cpu.sf == cpu.of) { pc = 0x11169e0e; continue; }
  pc = 0x11169de3; continue;
 }
 0x11169de3 => {
  { let v: u32 = 0x80000000u32; cpu.ebx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.ebx, (cpu.ecx & 0xff)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.edi.wrapping_mul(1)); cpu.edi = v; }
  { let v: u32 = !cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx & cpu.r32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u8 = cpu.dec8(cpu.r8(0x0u32.wrapping_add(cpu.edi))); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  if !cpu.zf { pc = 0x11169e3c; continue; }
  pc = 0x11169e04; continue;
 }
 0x11169e04 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)) & cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x11169e3f; continue;
 }
 0x11169e0e => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.ebx = v; }
  { let v: u32 = cpu.shr32(cpu.ebx, (cpu.ecx & 0xff)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.edi.wrapping_mul(1)); cpu.edi = v; }
  { let v: u32 = 0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.ecx = v; }
  { let v: u32 = !cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) & cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = cpu.dec8(cpu.r8(0x0u32.wrapping_add(cpu.edi))); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x11169e3c; continue; }
  pc = 0x11169e31; continue;
 }
 0x11169e31 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)) & cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  pc = 0x11169e3f; continue;
 }
 0x11169e3c => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  pc = 0x11169e3f; continue;
 }
 0x11169e3f => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { cpu.sub32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  if cpu.zf { pc = 0x11169eef; continue; }
  pc = 0x11169e5b; continue;
 }
 0x11169e5b => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.esi.wrapping_mul(8))); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.esi.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x8u32.wrapping_add(cpu.edx))); }
  if !cpu.zf { pc = 0x11169ee0; continue; }
  pc = 0x11169e7c; continue;
 }
 0x11169e7c => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub32(cpu.esi, 0x20u32); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xbu32.wrapping_add(cpu.ebp), v); }
  if (cpu.sf == cpu.of) { pc = 0x11169eb1; continue; }
  pc = 0x11169e88; continue;
 }
 0x11169e88 => {
  { let v: u8 = cpu.inc8((cpu.ecx as u8)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8(cpu.r8(0xbu32.wrapping_add(cpu.ebp)), 0x0u8); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x4u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  if !cpu.zf { pc = 0x11169e9f; continue; }
  pc = 0x11169e94; continue;
 }
 0x11169e94 => {
  { let v: u32 = 0x80000000u32; cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.edi, (cpu.ecx & 0xff)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)) | cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x11169e9f; continue;
 }
 0x11169e9f => {
  { let v: u32 = 0x80000000u32; cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.edi, (cpu.ecx & 0xff)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4))) | cpu.edi; cpu.w32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x11169ee0; continue;
 }
 0x11169eb1 => {
  { let v: u8 = cpu.inc8((cpu.ecx as u8)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8(cpu.r8(0xbu32.wrapping_add(cpu.ebp)), 0x0u8); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x4u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  if !cpu.zf { pc = 0x11169eca; continue; }
  pc = 0x11169ebd; continue;
 }
 0x11169ebd => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.edi, (cpu.ecx & 0xff)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)) | cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  pc = 0x11169eca; continue;
 }
 0x11169eca => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.esi = v; }
  { let v: u32 = cpu.shr32(cpu.esi, (cpu.ecx & 0xff)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)) | cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x11169ee0; continue;
 }
 0x11169ee0 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  pc = 0x11169ee3; continue;
 }
 0x11169ee3 => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x11169ef2; continue; }
  pc = 0x11169ee7; continue;
 }
 0x11169ee7 => {
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(1)), v); }
  pc = 0x11169ef2; continue;
 }
 0x11169eef => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  pc = 0x11169ef2; continue;
 }
 0x11169ef2 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.edx).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  if !cpu.zf { pc = 0x11169f28; continue; }
  pc = 0x11169f0e; continue;
 }
 0x11169f0e => {
  { cpu.sub32(cpu.ebx, cpu.r32(0x11188690u32)); }
  if !cpu.zf { pc = 0x11169f28; continue; }
  pc = 0x11169f16; continue;
 }
 0x11169f16 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x11188688u32)); }
  if !cpu.zf { pc = 0x11169f28; continue; }
  pc = 0x11169f21; continue;
 }
 0x11169f21 => {
  { let v: u32 = cpu.and32(cpu.r32(0x11188690u32), 0x0u32); cpu.w32(0x11188690u32, v); }
  pc = 0x11169f28; continue;
 }
 0x11169f28 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.edx); cpu.eax = v; }
  pc = 0x11169f30; continue;
 }
 0x11169f30 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11169f35(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11169f35); }
 let mut pc: u32 = 0x11169f35;
 loop { match pc {
 0x11169f35 => {
  { let v: u32 = cpu.r32(0x11188694u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x11188684u32); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.zf { pc = 0x11169f78; continue; }
  pc = 0x11169f48; continue;
 }
 0x11169f48 => {
  { let v: u32 = 0x50u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x11188698u32); cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x1118869cu32); cpu.push(v); }
  let t = cpu.r32(0x11175098u32); cpu.push(0x11169f63); cpu.call(t);
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x11169fc8; continue; }
  pc = 0x11169f67; continue;
 }
 0x11169f67 => {
  { let v: u32 = cpu.r32(0x11188684u32).wrapping_add(0x10u32); cpu.w32(0x11188684u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x11188698u32, v); }
  { let v: u32 = cpu.r32(0x11188694u32); cpu.eax = v; }
  pc = 0x11169f78; continue;
 }
 0x11169f78 => {
  { let v: u32 = cpu.r32(0x11188698u32); cpu.ecx = v; }
  { let v = 0x41c4u32; cpu.push(v); }
  { let v = 0x8u32; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v = cpu.r32(0x1118869cu32); cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.esi = v; }
  let t = cpu.r32(0x11175090u32); cpu.push(0x11169f97); cpu.call(t);
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  if cpu.zf { pc = 0x11169fc8; continue; }
  pc = 0x11169f9e; continue;
 }
 0x11169f9e => {
  { let v = 0x4u32; cpu.push(v); }
  { let v = 0x2000u32; cpu.push(v); }
  { let v = 0x100000u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0x11175070u32); cpu.push(0x11169fb1); cpu.call(t);
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  if !cpu.zf { pc = 0x11169fcc; continue; }
  pc = 0x11169fb8; continue;
 }
 0x11169fb8 => {
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x1118869cu32); cpu.push(v); }
  let t = cpu.r32(0x11175094u32); cpu.push(0x11169fc8); cpu.call(t);
  pc = 0x11169fc8; continue;
 }
 0x11169fc8 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x11169fe3; continue;
 }
 0x11169fcc => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)) | 0xffffffffu32; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0x11188694u32)); cpu.w32(0x11188694u32, v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0xffffffffu32); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x11169fe3; continue;
 }
 0x11169fe3 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11169fe6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11169fe6); }
 let mut pc: u32 = 0x11169fe6;
 loop { match pc {
 0x11169fe6 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ecx)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x11169ff8; continue;
 }
 0x11169ff8 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1116a001; continue; }
  pc = 0x11169ffc; continue;
 }
 0x11169ffc => {
  { let v: u32 = cpu.shl32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  pc = 0x11169ff8; continue;
 }
 0x1116a001 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v = 0x3fu32; cpu.push(v); }
  { let v: u32 = cpu.imul2_32(cpu.eax, 0x204u32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  { let v: u32 = 0x144u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116a016; continue;
 }
 0x1116a016 => {
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax.wrapping_add(0x8u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  if !cpu.zf { pc = 0x1116a016; continue; }
  pc = 0x1116a022; continue;
 }
 0x1116a022 => {
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v = 0x4u32; cpu.push(v); }
  { let v: u32 = cpu.shl32(cpu.edi, 15u32); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.r32(0xcu32.wrapping_add(cpu.ecx))); cpu.edi = v; }
  { let v = 0x1000u32; cpu.push(v); }
  { let v = 0x8000u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0x11175070u32); cpu.push(0x1116a03d); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1116a049; continue; }
  pc = 0x1116a041; continue;
 }
 0x1116a041 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x1116a0dc; continue;
 }
 0x1116a049 => {
  { let v: u32 = 0x7000u32.wrapping_add(cpu.edi); cpu.edx = v; }
  { cpu.sub32(cpu.edi, cpu.edx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1116a08f; continue; }
  pc = 0x1116a053; continue;
 }
 0x1116a053 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.edi); cpu.eax = v; }
  pc = 0x1116a056; continue;
 }
 0x1116a056 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.eax)) | 0xffffffffu32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xfecu32.wrapping_add(cpu.eax)) | 0xffffffffu32; cpu.w32(0xfecu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0xffcu32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = 0xff0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0xffffeffcu32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0xff0u32; cpu.w32(0xfe8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax.wrapping_add(0x1000u32); cpu.eax = v; }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.edx); }
  if (cpu.cf || cpu.zf) { pc = 0x1116a056; continue; }
  pc = 0x1116a08f; continue;
 }
 0x1116a08f => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x1f8u32); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.edx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esi).wrapping_add(cpu.ebx.wrapping_mul(4))) & 0x0u32; cpu.w32(0x44u32.wrapping_add(cpu.esi).wrapping_add(cpu.ebx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.edi; cpu.w32(0xc4u32.wrapping_add(cpu.esi).wrapping_add(cpu.ebx.wrapping_mul(4)), v); }
  { let v: u8 = cpu.r8(0x43u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.inc8((cpu.ecx as u8)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x43u32.wrapping_add(cpu.esi), v); }
  if !cpu.zf { pc = 0x1116a0cc; continue; }
  pc = 0x1116a0c9; continue;
 }
 0x1116a0c9 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)) | cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  pc = 0x1116a0cc; continue;
 }
 0x1116a0cc => {
  { let v: u32 = 0x80000000u32; cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.edx, (cpu.ecx & 0xff)); cpu.edx = v; }
  { let v: u32 = !cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.and32(cpu.r32(0x8u32.wrapping_add(cpu.eax)), cpu.edx); cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  pc = 0x1116a0dc; continue;
 }
 0x1116a0dc => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116a0e1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116a0e1); }
 let mut pc: u32 = 0x1116a0e1;
 loop { match pc {
 0x1116a0e1 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { let v: u32 = 0x17u32.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.r32(0xcu32.wrapping_add(cpu.ecx))); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.esi & 0xfffffff0u32; cpu.esi = v; }
  { let v: u32 = cpu.shr32(cpu.edx, 15u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.imul2_32(cpu.ecx, 0x204u32); cpu.ecx = v; }
  { let v: u32 = 0x144u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.esi, cpu.ecx); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.edi.wrapping_mul(1))); cpu.ebx = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.edi.wrapping_mul(1)); cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1116a28f; continue; }
  pc = 0x1116a130; continue;
 }
 0x1116a130 => {
  { cpu.and8((cpu.ebx as u8), 0x1u8); }
  if !cpu.zf { pc = 0x1116a288; continue; }
  pc = 0x1116a139; continue;
 }
 0x1116a139 => {
  { let v: u32 = cpu.ebx.wrapping_add(cpu.ecx); cpu.ebx = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1116a288; continue; }
  pc = 0x1116a143; continue;
 }
 0x1116a143 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 4u32); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x3fu32); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  if (cpu.cf || cpu.zf) { pc = 0x1116a158; continue; }
  pc = 0x1116a152; continue;
 }
 0x1116a152 => {
  { let v = 0x3fu32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116a158; continue;
 }
 0x1116a158 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.r32(0x8u32.wrapping_add(cpu.edi))); }
  if !cpu.zf { pc = 0x1116a1a8; continue; }
  pc = 0x1116a160; continue;
 }
 0x1116a160 => {
  { cpu.sub32(cpu.ecx, 0x20u32); }
  if !cpu.cf { pc = 0x1116a184; continue; }
  pc = 0x1116a165; continue;
 }
 0x1116a165 => {
  { let v: u32 = 0x80000000u32; cpu.ebx = v; }
  { let v: u32 = cpu.shr32(cpu.ebx, (cpu.ecx & 0xff)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = !cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4))) & cpu.ebx; cpu.w32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  { let v: u8 = cpu.dec8(cpu.r8(0x0u32.wrapping_add(cpu.ecx))); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  if !cpu.zf { pc = 0x1116a1a8; continue; }
  pc = 0x1116a17d; continue;
 }
 0x1116a17d => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) & cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1116a1a8; continue;
 }
 0x1116a184 => {
  { let v: u32 = cpu.ecx.wrapping_add(0xffffffe0u32); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.ebx = v; }
  { let v: u32 = cpu.shr32(cpu.ebx, (cpu.ecx & 0xff)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = !cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4))) & cpu.ebx; cpu.w32(0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  { let v: u8 = cpu.dec8(cpu.r8(0x0u32.wrapping_add(cpu.ecx))); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  if !cpu.zf { pc = 0x1116a1a8; continue; }
  pc = 0x1116a1a2; continue;
 }
 0x1116a1a2 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)) & cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1116a1a8; continue;
 }
 0x1116a1a8 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.esi); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)).wrapping_add(cpu.ecx); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1116a276; continue; }
  pc = 0x1116a1cc; continue;
 }
 0x1116a1cc => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.edi, 4u32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.ecx = v; }
  { cpu.sub32(cpu.edi, 0x3fu32); }
  if (cpu.cf || cpu.zf) { pc = 0x1116a1e2; continue; }
  pc = 0x1116a1df; continue;
 }
 0x1116a1df => {
  { let v = 0x3fu32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x1116a1e2; continue;
 }
 0x1116a1e2 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edi.wrapping_mul(8)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.r32(0x8u32.wrapping_add(cpu.ecx))); }
  if !cpu.zf { pc = 0x1116a264; continue; }
  pc = 0x1116a208; continue;
 }
 0x1116a208 => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub32(cpu.edi, 0x20u32); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x13u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.inc8((cpu.ecx as u8)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x4u32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  if !cpu.cf { pc = 0x1116a23b; continue; }
  pc = 0x1116a21a; continue;
 }
 0x1116a21a => {
  { cpu.sub8(cpu.r8(0x13u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x1116a22e; continue; }
  pc = 0x1116a220; continue;
 }
 0x1116a220 => {
  { let v: u32 = 0x80000000u32; cpu.ebx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.ebx, (cpu.ecx & 0xff)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1116a22e; continue;
 }
 0x1116a22e => {
  { let v: u32 = 0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0x80000000u32; cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  pc = 0x1116a260; continue;
 }
 0x1116a23b => {
  { cpu.sub8(cpu.r8(0x13u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x1116a251; continue; }
  pc = 0x1116a241; continue;
 }
 0x1116a241 => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.ebx = v; }
  { let v: u32 = cpu.shr32(cpu.ebx, (cpu.ecx & 0xff)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)) | cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1116a251; continue;
 }
 0x1116a251 => {
  { let v: u32 = 0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.edx = v; }
  pc = 0x1116a260; continue;
 }
 0x1116a260 => {
  { let v: u32 = cpu.shr32(cpu.edx, (cpu.ecx & 0xff)); cpu.edx = v; }
  { let v: u32 = cpu.or32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1116a264; continue;
 }
 0x1116a264 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.edx).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  pc = 0x1116a279; continue;
 }
 0x1116a276 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  pc = 0x1116a279; continue;
 }
 0x1116a279 => {
  { let v: u32 = 0x1u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.edx).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  pc = 0x1116a3cf; continue;
 }
 0x1116a288 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1116a3d2; continue;
 }
 0x1116a28f => {
  if (cpu.sf == cpu.of) { pc = 0x1116a3cf; continue; }
  pc = 0x1116a295; continue;
 }
 0x1116a295 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)).wrapping_sub(cpu.esi); cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x1u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebx).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.sar32(cpu.esi, 4u32); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebx), v); }
  { cpu.sub32(cpu.esi, 0x3fu32); }
  if (cpu.cf || cpu.zf) { pc = 0x1116a2ba; continue; }
  pc = 0x1116a2b7; continue;
 }
 0x1116a2b7 => {
  { let v = 0x3fu32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x1116a2ba; continue;
 }
 0x1116a2ba => {
  { cpu.and8(cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x1u8); }
  if !cpu.zf { pc = 0x1116a349; continue; }
  pc = 0x1116a2c4; continue;
 }
 0x1116a2c4 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.sar32(cpu.esi, 4u32); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x3fu32); }
  if (cpu.cf || cpu.zf) { pc = 0x1116a2d3; continue; }
  pc = 0x1116a2d0; continue;
 }
 0x1116a2d0 => {
  { let v = 0x3fu32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x1116a2d3; continue;
 }
 0x1116a2d3 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x8u32.wrapping_add(cpu.edi))); }
  if !cpu.zf { pc = 0x1116a322; continue; }
  pc = 0x1116a2db; continue;
 }
 0x1116a2db => {
  { cpu.sub32(cpu.esi, 0x20u32); }
  if !cpu.cf { pc = 0x1116a2fe; continue; }
  pc = 0x1116a2e0; continue;
 }
 0x1116a2e0 => {
  { let v: u32 = 0x80000000u32; cpu.ebx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.ebx, (cpu.ecx & 0xff)); cpu.ebx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.esi = v; }
  { let v: u32 = !cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4))) & cpu.ebx; cpu.w32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  { let v: u8 = cpu.dec8(cpu.r8(0x0u32.wrapping_add(cpu.esi))); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  if !cpu.zf { pc = 0x1116a31f; continue; }
  pc = 0x1116a2f7; continue;
 }
 0x1116a2f7 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) & cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1116a31f; continue;
 }
 0x1116a2fe => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.ebx = v; }
  { let v: u32 = cpu.shr32(cpu.ebx, (cpu.ecx & 0xff)); cpu.ebx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = !cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4))) & cpu.ebx; cpu.w32(0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  { let v: u8 = cpu.dec8(cpu.r8(0x0u32.wrapping_add(cpu.ecx))); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  if !cpu.zf { pc = 0x1116a31f; continue; }
  pc = 0x1116a319; continue;
 }
 0x1116a319 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)) & cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1116a31f; continue;
 }
 0x1116a31f => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  pc = 0x1116a322; continue;
 }
 0x1116a322 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.sar32(cpu.esi, 4u32); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x3fu32); }
  if (cpu.cf || cpu.zf) { pc = 0x1116a349; continue; }
  pc = 0x1116a346; continue;
 }
 0x1116a346 => {
  { let v = 0x3fu32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x1116a349; continue;
 }
 0x1116a349 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.esi.wrapping_mul(8))); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.esi.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x8u32.wrapping_add(cpu.ebx))); }
  if !cpu.zf { pc = 0x1116a3c6; continue; }
  pc = 0x1116a36a; continue;
 }
 0x1116a36a => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub32(cpu.esi, 0x20u32); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xfu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.inc8((cpu.ecx as u8)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x4u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  if !cpu.cf { pc = 0x1116a39d; continue; }
  pc = 0x1116a37c; continue;
 }
 0x1116a37c => {
  { cpu.sub8(cpu.r8(0xfu32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x1116a390; continue; }
  pc = 0x1116a382; continue;
 }
 0x1116a382 => {
  { let v: u32 = 0x80000000u32; cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.edi, (cpu.ecx & 0xff)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1116a390; continue;
 }
 0x1116a390 => {
  { let v: u32 = 0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0x80000000u32; cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  pc = 0x1116a3c2; continue;
 }
 0x1116a39d => {
  { cpu.sub8(cpu.r8(0xfu32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x1116a3b3; continue; }
  pc = 0x1116a3a3; continue;
 }
 0x1116a3a3 => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.edi, (cpu.ecx & 0xff)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)) | cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1116a3b3; continue;
 }
 0x1116a3b3 => {
  { let v: u32 = 0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.edx = v; }
  pc = 0x1116a3c2; continue;
 }
 0x1116a3c2 => {
  { let v: u32 = cpu.shr32(cpu.edx, (cpu.ecx & 0xff)); cpu.edx = v; }
  { let v: u32 = cpu.or32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1116a3c6; continue;
 }
 0x1116a3c6 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(1)), v); }
  pc = 0x1116a3cf; continue;
 }
 0x1116a3cf => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x1116a3d2; continue;
 }
 0x1116a3d2 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116a3d7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116a3d7); }
 let mut pc: u32 = 0x1116a3d7;
 loop { match pc {
 0x1116a3d7 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.round(cpu.st(0)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf64(0xfffffff8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf64(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116a3e9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116a3e9); }
 let mut pc: u32 = 0x1116a3e9;
 loop { match pc {
 0x1116a3e9 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and8((cpu.eax as u8), 0x83u8); }
  if cpu.zf { pc = 0x1116a4bd; continue; }
  pc = 0x1116a3f9; continue;
 }
 0x1116a3f9 => {
  { cpu.and8((cpu.eax as u8), 0x40u8); }
  if !cpu.zf { pc = 0x1116a4bd; continue; }
  pc = 0x1116a401; continue;
 }
 0x1116a401 => {
  { cpu.and8((cpu.eax as u8), 0x2u8); }
  if cpu.zf { pc = 0x1116a40f; continue; }
  pc = 0x1116a405; continue;
 }
 0x1116a405 => {
  { let v: u8 = (cpu.eax as u8) | 0x20u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x1116a4bd; continue;
 }
 0x1116a40f => {
  { let v: u8 = (cpu.eax as u8) | 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and16((cpu.eax as u16), 0x10cu16); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  if !cpu.zf { pc = 0x1116a423; continue; }
  pc = 0x1116a41a; continue;
 }
 0x1116a41a => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1116a420); f_1116badb(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1116a428; continue;
 }
 0x1116a423 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x1116a428; continue;
 }
 0x1116a428 => {
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x1116a436); f_1116cadf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1116a4ac; continue; }
  pc = 0x1116a440; continue;
 }
 0x1116a440 => {
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x1116a4ac; continue; }
  pc = 0x1116a445; continue;
 }
 0x1116a445 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { cpu.and8((cpu.edx as u8), 0x82u8); }
  if !cpu.zf { pc = 0x1116a481; continue; }
  pc = 0x1116a44d; continue;
 }
 0x1116a44d => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.sub32(cpu.ecx, 0xffffffffu32); }
  if cpu.zf { pc = 0x1116a46a; continue; }
  pc = 0x1116a456; continue;
 }
 0x1116a456 => {
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.sar32(cpu.edi, 5u32); cpu.edi = v; }
  { let v: u32 = cpu.ecx & 0x1fu32; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11188580u32.wrapping_add(cpu.edi.wrapping_mul(4))); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(8)); cpu.edi = v; }
  pc = 0x1116a46f; continue;
 }
 0x1116a46a => {
  { let v: u32 = 0x11184458u32; cpu.edi = v; }
  pc = 0x1116a46f; continue;
 }
 0x1116a46f => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u8 = (cpu.ecx as u8) & 0x82u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), 0x82u8); }
  if !cpu.zf { pc = 0x1116a481; continue; }
  pc = 0x1116a47b; continue;
 }
 0x1116a47b => {
  { let v: u8 = ((cpu.edx >> 8) as u8) | 0x20u8; cpu.edx = (cpu.edx & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x1116a481; continue;
 }
 0x1116a481 => {
  { cpu.sub32(cpu.r32(0x18u32.wrapping_add(cpu.esi)), 0x200u32); }
  if !cpu.zf { pc = 0x1116a49e; continue; }
  pc = 0x1116a48a; continue;
 }
 0x1116a48a => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.and8((cpu.ecx as u8), 0x8u8); }
  if cpu.zf { pc = 0x1116a49e; continue; }
  pc = 0x1116a492; continue;
 }
 0x1116a492 => {
  { cpu.and8(((cpu.ecx >> 8) as u8), 0x4u8); }
  if !cpu.zf { pc = 0x1116a49e; continue; }
  pc = 0x1116a497; continue;
 }
 0x1116a497 => {
  { let v: u32 = 0x1000u32; cpu.w32(0x18u32.wrapping_add(cpu.esi), v); }
  pc = 0x1116a49e; continue;
 }
 0x1116a49e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)) as u32; cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116a4ac => {
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x10u32; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x10u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)) | cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)) & 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  pc = 0x1116a4bd; continue;
 }
 0x1116a4bd => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116a4c2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116a4c2); }
 let mut pc: u32 = 0x1116a4c2;
 loop { match pc {
 0x1116a4c2 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.r32(0x1118732cu32), 0x0u32); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.zf { pc = 0x1116a4e6; continue; }
  pc = 0x1116a4d4; continue;
 }
 0x1116a4d4 => {
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1116a4df); f_11161bc0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1116a62b; continue;
 }
 0x1116a4e6 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = 0x200u32; cpu.edi = v; }
  pc = 0x1116a4fe; continue;
 }
 0x1116a4fe => {
  { let v: u16 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)) as u16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u32 = (cpu.eax as u8) as u32; cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { cpu.and8(cpu.r8(0x11187441u32.wrapping_add(cpu.edx)), 0x4u8); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x1116a569; continue; }
  pc = 0x1116a515; continue;
 }
 0x1116a515 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), 0x0u8); }
  if !cpu.zf { pc = 0x1116a51e; continue; }
  pc = 0x1116a51a; continue;
 }
 0x1116a51a => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x1116a586; continue;
 }
 0x1116a51e => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.r32(0x1118731cu32); cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x11187544u32); cpu.push(v); }
  cpu.push(0x1116a53b); f_1116911c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x20u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x1116a54a; continue; }
  pc = 0x1116a543; continue;
 }
 0x1116a543 => {
  { let v: u16 = cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)) as u16; cpu.esi = (cpu.esi & 0xffff0000) | v as u32; }
  pc = 0x1116a561; continue;
 }
 0x1116a54a => {
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if !cpu.zf { pc = 0x1116a61b; continue; }
  pc = 0x1116a552; continue;
 }
 0x1116a552 => {
  { let v: u16 = cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)) as u16; cpu.esi = (cpu.esi & 0xffff0000) | v as u32; }
  { let v: u16 = cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)) as u16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.shl32(cpu.esi, 8u32); cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  pc = 0x1116a561; continue;
 }
 0x1116a561 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x8u32.wrapping_add(cpu.ebp))); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116a586; continue;
 }
 0x1116a569 => {
  { let v: u32 = (cpu.eax as u16) as u32; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x11187441u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8) & 0x10u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), 0x10u8); }
  if !cpu.zf { pc = 0x1116a584; continue; }
  pc = 0x1116a57a; continue;
 }
 0x1116a57a => {
  { let v: u16 = cpu.r8(0x11187340u32.wrapping_add(cpu.eax)) as u16; cpu.esi = (cpu.esi & 0xffff0000) | v as u32; }
  pc = 0x1116a586; continue;
 }
 0x1116a584 => {
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x1116a586; continue;
 }
 0x1116a586 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u16 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)) as u16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u32 = (cpu.eax as u8) as u32; cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { cpu.and8(cpu.r8(0x11187441u32.wrapping_add(cpu.edx)), 0x4u8); }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x1116a5f0; continue; }
  pc = 0x1116a5a0; continue;
 }
 0x1116a5a0 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), 0x0u8); }
  if !cpu.zf { pc = 0x1116a5a9; continue; }
  pc = 0x1116a5a5; continue;
 }
 0x1116a5a5 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x1116a609; continue;
 }
 0x1116a5a9 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.r32(0x1118731cu32); cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x11187544u32); cpu.push(v); }
  cpu.push(0x1116a5c6); f_1116911c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x20u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x1116a5d5; continue; }
  pc = 0x1116a5ce; continue;
 }
 0x1116a5ce => {
  { let v: u16 = cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)) as u16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  pc = 0x1116a5e8; continue;
 }
 0x1116a5d5 => {
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if !cpu.zf { pc = 0x1116a61b; continue; }
  pc = 0x1116a5d9; continue;
 }
 0x1116a5d9 => {
  { let v: u16 = cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)) as u16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)) as u16; cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.shl32(cpu.eax, 8u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  pc = 0x1116a5e8; continue;
 }
 0x1116a5e8 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116a609; continue;
 }
 0x1116a5f0 => {
  { let v: u32 = (cpu.eax as u16) as u32; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x11187441u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8) & 0x10u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), 0x10u8); }
  if !cpu.zf { pc = 0x1116a609; continue; }
  pc = 0x1116a601; continue;
 }
 0x1116a601 => {
  { let v: u16 = cpu.r8(0x11187340u32.wrapping_add(cpu.eax)) as u16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  pc = 0x1116a609; continue;
 }
 0x1116a609 => {
  { cpu.sub16((cpu.eax as u16), (cpu.esi as u16)); }
  if !cpu.zf { pc = 0x1116a622; continue; }
  pc = 0x1116a60e; continue;
 }
 0x1116a60e => {
  { cpu.and16((cpu.esi as u16), (cpu.esi as u16)); }
  if cpu.zf { pc = 0x1116a629; continue; }
  pc = 0x1116a613; continue;
 }
 0x1116a613 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  pc = 0x1116a4fe; continue;
 }
 0x1116a61b => {
  { let v: u32 = 0x7fffffffu32; cpu.eax = v; }
  pc = 0x1116a62b; continue;
 }
 0x1116a622 => {
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  pc = 0x1116a62b; continue;
 }
 0x1116a629 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1116a62b; continue;
 }
 0x1116a62b => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116a630(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116a630); }
 let mut pc: u32 = 0x1116a630;
 loop { match pc {
 0x1116a630 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x1118732cu32), cpu.eax); }
  if !cpu.zf { pc = 0x1116a64c; continue; }
  pc = 0x1116a63d; continue;
 }
 0x1116a63d => {
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1116a648); f_11163790(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116a64c => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  pc = 0x1116a651; continue;
 }
 0x1116a651 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.ecx = v; }
  { let v: u32 = (cpu.ecx as u8) as u32; cpu.esi = v; }
  { cpu.and8(cpu.r8(0x11187441u32.wrapping_add(cpu.esi)), 0x4u8); }
  if cpu.zf { pc = 0x1116a680; continue; }
  pc = 0x1116a662; continue;
 }
 0x1116a662 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.edx)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { cpu.and8((cpu.ebx as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x1116a67c; continue; }
  pc = 0x1116a66a; continue;
 }
 0x1116a66a => {
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.esi = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 8u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx | cpu.esi; cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), cpu.ecx); }
  if !cpu.zf { pc = 0x1116a687; continue; }
  pc = 0x1116a677; continue;
 }
 0x1116a677 => {
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.edx); cpu.eax = v; }
  pc = 0x1116a687; continue;
 }
 0x1116a67c => {
  { cpu.and32(cpu.eax, cpu.eax); }
  pc = 0x1116a683; continue;
 }
 0x1116a680 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), cpu.ecx); }
  pc = 0x1116a683; continue;
 }
 0x1116a683 => {
  if !cpu.zf { pc = 0x1116a687; continue; }
  pc = 0x1116a685; continue;
 }
 0x1116a685 => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  pc = 0x1116a687; continue;
 }
 0x1116a687 => {
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { cpu.and8((cpu.ebx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x1116a651; continue; }
  pc = 0x1116a68c; continue;
 }
 0x1116a68c => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116a690(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116a690); }
 let mut pc: u32 = 0x1116a690;
 loop { match pc {
 0x1116a690 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x11186d98u32, v); }
  { let v: u32 = 0x111842f0u32; cpu.eax = v; }
  pc = 0x1116a6a1; continue;
 }
 0x1116a6a1 => {
  { cpu.sub32(cpu.ecx, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x1116a6c5; continue; }
  pc = 0x1116a6a5; continue;
 }
 0x1116a6a5 => {
  { let v: u32 = cpu.eax.wrapping_add(0x8u32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { cpu.sub32(cpu.eax, 0x11184458u32); }
  if (cpu.sf != cpu.of) { pc = 0x1116a6a1; continue; }
  pc = 0x1116a6b0; continue;
 }
 0x1116a6b0 => {
  { cpu.sub32(cpu.ecx, 0x13u32); }
  if cpu.cf { pc = 0x1116a6d2; continue; }
  pc = 0x1116a6b5; continue;
 }
 0x1116a6b5 => {
  { cpu.sub32(cpu.ecx, 0x24u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1116a6d2; continue; }
  pc = 0x1116a6ba; continue;
 }
 0x1116a6ba => {
  { let v: u32 = 0xdu32; cpu.w32(0x11186d94u32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116a6c5 => {
  { let v: u32 = cpu.r32(0x111842f4u32.wrapping_add(cpu.edx.wrapping_mul(8))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x11186d94u32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116a6d2 => {
  { cpu.sub32(cpu.ecx, 0xbcu32); }
  if cpu.cf { pc = 0x1116a6ec; continue; }
  pc = 0x1116a6da; continue;
 }
 0x1116a6da => {
  { cpu.sub32(cpu.ecx, 0xcau32); }
  { let v: u32 = 0x8u32; cpu.w32(0x11186d94u32, v); }
  if (cpu.cf || cpu.zf) { pc = 0x1116a6f6; continue; }
  pc = 0x1116a6ec; continue;
 }
 0x1116a6ec => {
  { let v: u32 = 0x16u32; cpu.w32(0x11186d94u32, v); }
  pc = 0x1116a6f6; continue;
 }
 0x1116a6f6 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116a6f7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116a6f7); }
 let mut pc: u32 = 0x1116a6f7;
 loop { match pc {
 0x1116a6f7 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v = cpu.edi; cpu.push(v); }
  if cpu.zf { pc = 0x1116a789; continue; }
  pc = 0x1116a707; continue;
 }
 0x1116a707 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ebx)), 0x0u8); }
  if cpu.zf { pc = 0x1116a789; continue; }
  pc = 0x1116a70c; continue;
 }
 0x1116a70c => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { pc = 0x1116a737; continue; }
  pc = 0x1116a713; continue;
 }
 0x1116a713 => {
  { let v = 0x104u32; cpu.push(v); }
  cpu.push(0x1116a71d); f_111631dd(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { pc = 0x1116a730; continue; }
  pc = 0x1116a724; continue;
 }
 0x1116a724 => {
  { let v: u32 = 0xcu32; cpu.w32(0x11186d94u32, v); }
  pc = 0x1116a781; continue;
 }
 0x1116a730 => {
  { let v: u32 = 0x104u32; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116a737; continue;
 }
 0x1116a737 => {
  { let v: u32 = 0xcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x111750f4u32); cpu.push(0x1116a746); cpu.call(t);
  { cpu.sub32(cpu.eax, cpu.r32(0x10u32.wrapping_add(cpu.ebp))); }
  if cpu.cf { pc = 0x1116a764; continue; }
  pc = 0x1116a74b; continue;
 }
 0x1116a74b => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x1116a758; continue; }
  pc = 0x1116a751; continue;
 }
 0x1116a751 => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1116a757); f_11163251(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1116a758; continue;
 }
 0x1116a758 => {
  { let v: u32 = 0x22u32; cpu.w32(0x11186d94u32, v); }
  pc = 0x1116a781; continue;
 }
 0x1116a764 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1116a785; continue; }
  pc = 0x1116a768; continue;
 }
 0x1116a768 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), cpu.eax); }
  if !cpu.zf { pc = 0x1116a774; continue; }
  pc = 0x1116a76d; continue;
 }
 0x1116a76d => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1116a773); f_11163251(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1116a774; continue;
 }
 0x1116a774 => {
  let t = cpu.r32(0x1117509cu32); cpu.push(0x1116a77a); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116a780); f_1116a690(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1116a781; continue;
 }
 0x1116a781 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1116a796; continue;
 }
 0x1116a785 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x1116a796; continue;
 }
 0x1116a789 => {
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1116a794); f_1116d0b5(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1116a796; continue;
 }
 0x1116a796 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116a79a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116a79a); }
 let mut pc: u32 = 0x1116a79a;
 loop { match pc {
 0x1116a79a => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x104u32); cpu.esp = v; }
  { let v: u32 = 0xfffffefcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x104u32; cpu.push(v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  let t = cpu.r32(0x111750f8u32); cpu.push(0x1116a7b8); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1116a7d8; continue; }
  pc = 0x1116a7bc; continue;
 }
 0x1116a7bc => {
  { cpu.sub8(cpu.r8(0xfffffefdu32.wrapping_add(cpu.ebp)), 0x3au8); }
  if !cpu.zf { pc = 0x1116a7d8; continue; }
  pc = 0x1116a7c5; continue;
 }
 0x1116a7c5 => {
  { let v: u32 = cpu.r8(0xfffffefcu32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116a7d2); f_1116d1d0(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.sub32(cpu.esi, 0x40u32); cpu.esi = v; }
  pc = 0x1116a7d8; continue;
 }
 0x1116a7d8 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116a7dd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116a7dd); }
 let mut pc: u32 = 0x1116a7dd;
 loop { match pc {
 0x1116a7dd => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0xffu32); }
  if (cpu.cf || cpu.zf) { pc = 0x1116a83e; continue; }
  pc = 0x1116a7ed; continue;
 }
 0x1116a7ed => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0xbu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.shr32(cpu.eax, 8u32); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xau32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = (cpu.eax as u8) as u32; cpu.eax = v; }
  { cpu.and8(cpu.r8(0x11187441u32.wrapping_add(cpu.eax)), 0x4u8); }
  if cpu.zf { pc = 0x1116a853; continue; }
  pc = 0x1116a804; continue;
 }
 0x1116a804 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.r32(0x1118731cu32); cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xau32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x100u32; cpu.push(v); }
  { let v = cpu.r32(0x11187544u32); cpu.push(v); }
  cpu.push(0x1116a828); f_1116911c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x20u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1116a853; continue; }
  pc = 0x1116a82f; continue;
 }
 0x1116a82f => {
  { let v: u32 = cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  { let v: u32 = cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)) as u32; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 8u32); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, cpu.ecx); cpu.eax = v; }
  pc = 0x1116a855; continue;
 }
 0x1116a83e => {
  { let v: u8 = cpu.r8(0x11187441u32.wrapping_add(cpu.ebx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8) & 0x10u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0x10u8); }
  if !cpu.zf { pc = 0x1116a853; continue; }
  pc = 0x1116a84a; continue;
 }
 0x1116a84a => {
  { let v: u32 = cpu.r8(0x11187340u32.wrapping_add(cpu.ebx)) as u32; cpu.eax = v; }
  pc = 0x1116a855; continue;
 }
 0x1116a853 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  pc = 0x1116a855; continue;
 }
 0x1116a855 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116a858(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116a858); }
 let mut pc: u32 = 0x1116a858;
 loop { match pc {
 0x1116a858 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0x1118732cu32), cpu.ebx); }
  if !cpu.zf { pc = 0x1116a874; continue; }
  pc = 0x1116a863; continue;
 }
 0x1116a863 => {
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x1116a870); f_1116d2a0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116a874 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x1116a8d1; continue; }
  pc = 0x1116a87e; continue;
 }
 0x1116a87e => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  pc = 0x1116a882; continue;
 }
 0x1116a882 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.esi)), (cpu.ebx as u8)); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  if cpu.zf { pc = 0x1116a8b7; continue; }
  pc = 0x1116a888; continue;
 }
 0x1116a888 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = (cpu.edx as u8) as u32; cpu.edi = v; }
  { cpu.and8(cpu.r8(0x11187441u32.wrapping_add(cpu.edi)), 0x4u8); }
  if cpu.zf { pc = 0x1116a8ae; continue; }
  pc = 0x1116a896; continue;
 }
 0x1116a896 => {
  { cpu.sub8((cpu.edx as u8), cpu.r8(0x0u32.wrapping_add(cpu.ecx))); }
  if !cpu.zf { pc = 0x1116a8a2; continue; }
  pc = 0x1116a89a; continue;
 }
 0x1116a89a => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), cpu.r8(0x1u32.wrapping_add(cpu.ecx))); }
  if cpu.zf { pc = 0x1116a8b7; continue; }
  pc = 0x1116a8a2; continue;
 }
 0x1116a8a2 => {
  { cpu.sub8(cpu.r8(0x1u32.wrapping_add(cpu.eax)), (cpu.ebx as u8)); }
  { let v: u32 = 0x1u32.wrapping_add(cpu.eax); cpu.edx = v; }
  if cpu.zf { pc = 0x1116a8b7; continue; }
  pc = 0x1116a8aa; continue;
 }
 0x1116a8aa => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  pc = 0x1116a8b2; continue;
 }
 0x1116a8ae => {
  { cpu.sub8((cpu.edx as u8), cpu.r8(0x0u32.wrapping_add(cpu.ecx))); }
  if cpu.zf { pc = 0x1116a8b7; continue; }
  pc = 0x1116a8b2; continue;
 }
 0x1116a8b2 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x1116a888; continue; }
  pc = 0x1116a8b7; continue;
 }
 0x1116a8b7 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x1116a8d1; continue; }
  pc = 0x1116a8bb; continue;
 }
 0x1116a8bb => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)) as u32; cpu.eax = v; }
  { cpu.and8(cpu.r8(0x11187441u32.wrapping_add(cpu.eax)), 0x4u8); }
  if cpu.zf { pc = 0x1116a8cc; continue; }
  pc = 0x1116a8c7; continue;
 }
 0x1116a8c7 => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x1116a8d1; continue; }
  pc = 0x1116a8cc; continue;
 }
 0x1116a8cc => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x1116a882; continue; }
  pc = 0x1116a8d1; continue;
 }
 0x1116a8d1 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u8 = cpu.neg8((cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.and32(cpu.eax, cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116a8dd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116a8dd); }
 let mut pc: u32 = 0x1116a8dd;
 loop { match pc {
 0x1116a8dd => {
  { let v: u32 = cpu.esp.wrapping_sub(0x44u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x100u32; cpu.push(v); }
  cpu.push(0x1116a8ee); f_111631dd(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x1116a8fd; continue; }
  pc = 0x1116a8f5; continue;
 }
 0x1116a8f5 => {
  { let v = 0x1bu32; cpu.push(v); }
  cpu.push(0x1116a8fc); f_11163e5d(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1116a8fd; continue;
 }
 0x1116a8fd => {
  { let v: u32 = cpu.esi; cpu.w32(0x11188580u32, v); }
  { let v: u32 = 0x20u32; cpu.w32(0x11188680u32, v); }
  { let v: u32 = 0x100u32.wrapping_add(cpu.esi); cpu.eax = v; }
  pc = 0x1116a913; continue;
 }
 0x1116a913 => {
  { cpu.sub32(cpu.esi, cpu.eax); }
  if !cpu.cf { pc = 0x1116a931; continue; }
  pc = 0x1116a917; continue;
 }
 0x1116a917 => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.esi)) & 0x0u8; cpu.w8(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) | 0xffffffffu32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = 0xau8; cpu.w8(0x5u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x11188580u32); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x8u32); cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x100u32); cpu.eax = v; }
  pc = 0x1116a913; continue;
 }
 0x1116a931 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175108u32); cpu.push(0x1116a93c); cpu.call(t);
  { cpu.sub16(cpu.r16(0x42u32.wrapping_add(cpu.esp)), 0x0u16); }
  if cpu.zf { pc = 0x1116aa0d; continue; }
  pc = 0x1116a948; continue;
 }
 0x1116a948 => {
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1116aa0d; continue; }
  pc = 0x1116a954; continue;
 }
 0x1116a954 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax); cpu.ebp = v; }
  { let v: u32 = 0x800u32; cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.ebp.wrapping_mul(1)); cpu.ebx = v; }
  if (cpu.sf != cpu.of) { pc = 0x1116a967; continue; }
  pc = 0x1116a965; continue;
 }
 0x1116a965 => {
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x1116a967; continue;
 }
 0x1116a967 => {
  { cpu.sub32(cpu.r32(0x11188680u32), cpu.esi); }
  if (cpu.sf == cpu.of) { pc = 0x1116a9c1; continue; }
  pc = 0x1116a96f; continue;
 }
 0x1116a96f => {
  { let v: u32 = 0x11188584u32; cpu.edi = v; }
  pc = 0x1116a974; continue;
 }
 0x1116a974 => {
  { let v = 0x100u32; cpu.push(v); }
  cpu.push(0x1116a97e); f_111631dd(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x1116a9bb; continue; }
  pc = 0x1116a983; continue;
 }
 0x1116a983 => {
  { let v: u32 = cpu.r32(0x11188680u32).wrapping_add(0x20u32); cpu.w32(0x11188680u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = 0x100u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  pc = 0x1116a992; continue;
 }
 0x1116a992 => {
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.cf { pc = 0x1116a9ae; continue; }
  pc = 0x1116a996; continue;
 }
 0x1116a996 => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.eax)) & 0x0u8; cpu.w8(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)) | 0xffffffffu32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = 0xau8; cpu.w8(0x5u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x8u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x100u32); cpu.ecx = v; }
  pc = 0x1116a992; continue;
 }
 0x1116a9ae => {
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { cpu.sub32(cpu.r32(0x11188680u32), cpu.esi); }
  if (cpu.sf != cpu.of) { pc = 0x1116a974; continue; }
  pc = 0x1116a9b9; continue;
 }
 0x1116a9b9 => {
  pc = 0x1116a9c1; continue;
 }
 0x1116a9bb => {
  { let v: u32 = cpu.r32(0x11188680u32); cpu.esi = v; }
  pc = 0x1116a9c1; continue;
 }
 0x1116a9c1 => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1116aa0d; continue; }
  pc = 0x1116a9c7; continue;
 }
 0x1116a9c7 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x1116aa04; continue; }
  pc = 0x1116a9ce; continue;
 }
 0x1116a9ce => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), 0x1u8); }
  if cpu.zf { pc = 0x1116aa04; continue; }
  pc = 0x1116a9d6; continue;
 }
 0x1116a9d6 => {
  { cpu.and8((cpu.ecx as u8), 0x8u8); }
  if !cpu.zf { pc = 0x1116a9e6; continue; }
  pc = 0x1116a9db; continue;
 }
 0x1116a9db => {
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175104u32); cpu.push(0x1116a9e2); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1116aa04; continue; }
  pc = 0x1116a9e6; continue;
 }
 0x1116a9e6 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 5u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx & 0x1fu32; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11188580u32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(8)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x4u32.wrapping_add(cpu.eax), v); }
  pc = 0x1116aa04; continue;
 }
 0x1116aa04 => {
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x4u32); cpu.ebx = v; }
  { cpu.sub32(cpu.edi, cpu.esi); }
  if (cpu.sf != cpu.of) { pc = 0x1116a9c7; continue; }
  pc = 0x1116aa0d; continue;
 }
 0x1116aa0d => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x1116aa0f; continue;
 }
 0x1116aa0f => {
  { let v: u32 = cpu.r32(0x11188580u32); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(8))), 0xffffffffu32); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(8)); cpu.esi = v; }
  if !cpu.zf { pc = 0x1116aa6a; continue; }
  pc = 0x1116aa1d; continue;
 }
 0x1116aa1d => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v: u8 = 0x81u8; cpu.w8(0x4u32.wrapping_add(cpu.esi), v); }
  if !cpu.zf { pc = 0x1116aa2a; continue; }
  pc = 0x1116aa25; continue;
 }
 0x1116aa25 => {
  { let v = 0xfffffff6u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x1116aa34; continue;
 }
 0x1116aa2a => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0xfffffff5u32); cpu.eax = v; }
  pc = 0x1116aa34; continue;
 }
 0x1116aa34 => {
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175100u32); cpu.push(0x1116aa3b); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.sub32(cpu.edi, 0xffffffffu32); }
  if cpu.zf { pc = 0x1116aa59; continue; }
  pc = 0x1116aa42; continue;
 }
 0x1116aa42 => {
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0x11175104u32); cpu.push(0x1116aa49); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1116aa59; continue; }
  pc = 0x1116aa4d; continue;
 }
 0x1116aa4d => {
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x1116aa5f; continue; }
  pc = 0x1116aa59; continue;
 }
 0x1116aa59 => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.esi)) | 0x40u8; cpu.w8(0x4u32.wrapping_add(cpu.esi), v); }
  pc = 0x1116aa6e; continue;
 }
 0x1116aa5f => {
  { cpu.sub32(cpu.eax, 0x3u32); }
  if !cpu.zf { pc = 0x1116aa6e; continue; }
  pc = 0x1116aa64; continue;
 }
 0x1116aa64 => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.esi)) | 0x8u8; cpu.w8(0x4u32.wrapping_add(cpu.esi), v); }
  pc = 0x1116aa6e; continue;
 }
 0x1116aa6a => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.esi)) | 0x80u8; cpu.w8(0x4u32.wrapping_add(cpu.esi), v); }
  pc = 0x1116aa6e; continue;
 }
 0x1116aa6e => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0x3u32); }
  if (cpu.sf != cpu.of) { pc = 0x1116aa0f; continue; }
  pc = 0x1116aa74; continue;
 }
 0x1116aa74 => {
  { let v = cpu.r32(0x11188680u32); cpu.push(v); }
  let t = cpu.r32(0x111750fcu32); cpu.push(0x1116aa80); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x44u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116aa88(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116aa88); }
 let mut pc: u32 = 0x1116aa88;
 loop { match pc {
 0x1116aa88 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x11188580u32; cpu.esi = v; }
  pc = 0x1116aa8e; continue;
 }
 0x1116aa8e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1116aa9e; continue; }
  pc = 0x1116aa94; continue;
 }
 0x1116aa94 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116aa9a); f_11163251(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) & 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1116aa9e; continue;
 }
 0x1116aa9e => {
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x11188680u32); }
  if (cpu.sf != cpu.of) { pc = 0x1116aa8e; continue; }
  pc = 0x1116aaa9; continue;
 }
 0x1116aaa9 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116aaab(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116aaab); }
 let mut pc: u32 = 0x1116aaab;
 loop { match pc {
 0x1116aaab => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0x111886a4u32), cpu.ebx); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.zf { pc = 0x1116aabd; continue; }
  pc = 0x1116aab8; continue;
 }
 0x1116aab8 => {
  cpu.push(0x1116aabd); f_1116d099(cpu);
  pc = 0x1116aabd; continue;
 }
 0x1116aabd => {
  { let v: u32 = cpu.r32(0x11186d5cu32); cpu.esi = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x1116aac5; continue;
 }
 0x1116aac5 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x1116aadd; continue; }
  pc = 0x1116aacb; continue;
 }
 0x1116aacb => {
  { cpu.sub8((cpu.eax as u8), 0x3du8); }
  if cpu.zf { pc = 0x1116aad0; continue; }
  pc = 0x1116aacf; continue;
 }
 0x1116aacf => {
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x1116aad0; continue;
 }
 0x1116aad0 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1116aad6); f_11167410(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.esi = v; }
  pc = 0x1116aac5; continue;
 }
 0x1116aadd => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.edi.wrapping_mul(4)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116aaea); f_111631dd(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  { let v: u32 = cpu.esi; cpu.w32(0x11186dbcu32, v); }
  if !cpu.zf { pc = 0x1116aaff; continue; }
  pc = 0x1116aaf7; continue;
 }
 0x1116aaf7 => {
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x1116aafe); f_11163e5d(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1116aaff; continue;
 }
 0x1116aaff => {
  { let v: u32 = cpu.r32(0x11186d5cu32); cpu.edi = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edi)), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x1116ab42; continue; }
  pc = 0x1116ab09; continue;
 }
 0x1116ab09 => {
  { let v = cpu.ebp; cpu.push(v); }
  pc = 0x1116ab0a; continue;
 }
 0x1116ab0a => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1116ab10); f_11167410(cpu);
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edi)), 0x3du8); }
  if cpu.zf { pc = 0x1116ab3b; continue; }
  pc = 0x1116ab19; continue;
 }
 0x1116ab19 => {
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x1116ab1f); f_111631dd(cpu);
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  if !cpu.zf { pc = 0x1116ab2e; continue; }
  pc = 0x1116ab26; continue;
 }
 0x1116ab26 => {
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x1116ab2d); f_11163e5d(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1116ab2e; continue;
 }
 0x1116ab2e => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x1116ab36); f_11167520(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1116ab3b; continue;
 }
 0x1116ab3b => {
  { let v: u32 = cpu.edi.wrapping_add(cpu.ebp); cpu.edi = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edi)), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x1116ab0a; continue; }
  pc = 0x1116ab41; continue;
 }
 0x1116ab41 => {
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  pc = 0x1116ab42; continue;
 }
 0x1116ab42 => {
  { let v = cpu.r32(0x11186d5cu32); cpu.push(v); }
  cpu.push(0x1116ab4d); f_11163251(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x11186d5cu32, v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x111886a0u32, v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116ab64(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116ab64); }
 let mut pc: u32 = 0x1116ab64;
 loop { match pc {
 0x1116ab64 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0x111886a4u32), cpu.ebx); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.zf { pc = 0x1116ab7b; continue; }
  pc = 0x1116ab76; continue;
 }
 0x1116ab76 => {
  cpu.push(0x1116ab7b); f_1116d099(cpu);
  pc = 0x1116ab7b; continue;
 }
 0x1116ab7b => {
  { let v: u32 = 0x11186f18u32; cpu.esi = v; }
  { let v = 0x104u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x1117510cu32); cpu.push(0x1116ab8d); cpu.call(t);
  { let v: u32 = cpu.r32(0x111886b0u32); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x11186dccu32, v); }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x1116aba0; continue; }
  pc = 0x1116ab9e; continue;
 }
 0x1116ab9e => {
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x1116aba0; continue;
 }
 0x1116aba0 => {
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1116abb0); f_1116abfd(cpu);
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116abbf); f_111631dd(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x18u32); cpu.esp = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if !cpu.zf { pc = 0x1116abd0; continue; }
  pc = 0x1116abc8; continue;
 }
 0x1116abc8 => {
  { let v = 0x8u32; cpu.push(v); }
  cpu.push(0x1116abcf); f_11163e5d(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1116abd0; continue;
 }
 0x1116abd0 => {
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1116abe6); f_1116abfd(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x11186db4u32, v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x11186db0u32, v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116abfd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116abfd); }
 let mut pc: u32 = 0x1116abfd;
 loop { match pc {
 0x1116abfd => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) & 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x1116ac27; continue; }
  pc = 0x1116ac1f; continue;
 }
 0x1116ac1f => {
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116ac27; continue;
 }
 0x1116ac27 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x22u8); }
  if !cpu.zf { pc = 0x1116ac70; continue; }
  pc = 0x1116ac2c; continue;
 }
 0x1116ac2c => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8((cpu.edx as u8), 0x22u8); }
  if cpu.zf { pc = 0x1116ac5e; continue; }
  pc = 0x1116ac35; continue;
 }
 0x1116ac35 => {
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x1116ac5e; continue; }
  pc = 0x1116ac39; continue;
 }
 0x1116ac39 => {
  { let v: u32 = (cpu.edx as u8) as u32; cpu.edx = v; }
  { cpu.and8(cpu.r8(0x11187441u32.wrapping_add(cpu.edx)), 0x4u8); }
  if cpu.zf { pc = 0x1116ac51; continue; }
  pc = 0x1116ac45; continue;
 }
 0x1116ac45 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1116ac51; continue; }
  pc = 0x1116ac4b; continue;
 }
 0x1116ac4b => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x1116ac51; continue;
 }
 0x1116ac51 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1116ac2c; continue; }
  pc = 0x1116ac57; continue;
 }
 0x1116ac57 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x1116ac2c; continue;
 }
 0x1116ac5e => {
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1116ac68; continue; }
  pc = 0x1116ac64; continue;
 }
 0x1116ac64 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) & 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x1116ac68; continue;
 }
 0x1116ac68 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x22u8); }
  if !cpu.zf { pc = 0x1116acb3; continue; }
  pc = 0x1116ac6d; continue;
 }
 0x1116ac6d => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x1116acb3; continue;
 }
 0x1116ac70 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1116ac7b; continue; }
  pc = 0x1116ac76; continue;
 }
 0x1116ac76 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x1116ac7b; continue;
 }
 0x1116ac7b => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = (cpu.edx as u8) as u32; cpu.ebx = v; }
  { cpu.and8(cpu.r8(0x11187441u32.wrapping_add(cpu.ebx)), 0x4u8); }
  if cpu.zf { pc = 0x1116ac96; continue; }
  pc = 0x1116ac8a; continue;
 }
 0x1116ac8a => {
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1116ac95; continue; }
  pc = 0x1116ac90; continue;
 }
 0x1116ac90 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x1116ac95; continue;
 }
 0x1116ac95 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x1116ac96; continue;
 }
 0x1116ac96 => {
  { cpu.sub8((cpu.edx as u8), 0x20u8); }
  if cpu.zf { pc = 0x1116aca4; continue; }
  pc = 0x1116ac9b; continue;
 }
 0x1116ac9b => {
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x1116aca8; continue; }
  pc = 0x1116ac9f; continue;
 }
 0x1116ac9f => {
  { cpu.sub8((cpu.edx as u8), 0x9u8); }
  if !cpu.zf { pc = 0x1116ac70; continue; }
  pc = 0x1116aca4; continue;
 }
 0x1116aca4 => {
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if !cpu.zf { pc = 0x1116acab; continue; }
  pc = 0x1116aca8; continue;
 }
 0x1116aca8 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  pc = 0x1116acb3; continue;
 }
 0x1116acab => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1116acb3; continue; }
  pc = 0x1116acaf; continue;
 }
 0x1116acaf => {
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.esi)) & 0x0u8; cpu.w8(0xffffffffu32.wrapping_add(cpu.esi), v); }
  pc = 0x1116acb3; continue;
 }
 0x1116acb3 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0x18u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116acb7; continue;
 }
 0x1116acb7 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); }
  if cpu.zf { pc = 0x1116ada0; continue; }
  pc = 0x1116acc0; continue;
 }
 0x1116acc0 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), 0x20u8); }
  if cpu.zf { pc = 0x1116accc; continue; }
  pc = 0x1116acc7; continue;
 }
 0x1116acc7 => {
  { cpu.sub8((cpu.edx as u8), 0x9u8); }
  if !cpu.zf { pc = 0x1116accf; continue; }
  pc = 0x1116accc; continue;
 }
 0x1116accc => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x1116acc0; continue;
 }
 0x1116accf => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); }
  if cpu.zf { pc = 0x1116ada0; continue; }
  pc = 0x1116acd8; continue;
 }
 0x1116acd8 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x1116ace4; continue; }
  pc = 0x1116acdc; continue;
 }
 0x1116acdc => {
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116ace4; continue;
 }
 0x1116ace4 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  pc = 0x1116ace9; continue;
 }
 0x1116ace9 => {
  { let v: u32 = 0x1u32; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x1116acf2; continue;
 }
 0x1116acf2 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x5cu8); }
  if !cpu.zf { pc = 0x1116acfb; continue; }
  pc = 0x1116acf7; continue;
 }
 0x1116acf7 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  pc = 0x1116acf2; continue;
 }
 0x1116acfb => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x22u8); }
  if !cpu.zf { pc = 0x1116ad2c; continue; }
  pc = 0x1116ad00; continue;
 }
 0x1116ad00 => {
  { cpu.and8((cpu.ebx as u8), 0x1u8); }
  if !cpu.zf { pc = 0x1116ad2a; continue; }
  pc = 0x1116ad05; continue;
 }
 0x1116ad05 => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.r32(0x18u32.wrapping_add(cpu.ebp)), cpu.edi); }
  if cpu.zf { pc = 0x1116ad19; continue; }
  pc = 0x1116ad0c; continue;
 }
 0x1116ad0c => {
  { cpu.sub8(cpu.r8(0x1u32.wrapping_add(cpu.eax)), 0x22u8); }
  { let v: u32 = 0x1u32.wrapping_add(cpu.eax); cpu.edx = v; }
  if !cpu.zf { pc = 0x1116ad19; continue; }
  pc = 0x1116ad15; continue;
 }
 0x1116ad15 => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  pc = 0x1116ad1c; continue;
 }
 0x1116ad19 => {
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116ad1c; continue;
 }
 0x1116ad1c => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { cpu.sub32(cpu.r32(0x18u32.wrapping_add(cpu.ebp)), cpu.edx); }
  { let v: u8 = (cpu.zf) as u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116ad2a; continue;
 }
 0x1116ad2a => {
  { let v: u32 = cpu.shr32(cpu.ebx, 1u32); cpu.ebx = v; }
  pc = 0x1116ad2c; continue;
 }
 0x1116ad2c => {
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x1116ad41; continue; }
  pc = 0x1116ad33; continue;
 }
 0x1116ad33 => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  pc = 0x1116ad34; continue;
 }
 0x1116ad34 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1116ad3c; continue; }
  pc = 0x1116ad38; continue;
 }
 0x1116ad38 => {
  { let v: u8 = 0x5cu8; cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x1116ad3c; continue;
 }
 0x1116ad3c => {
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  if !cpu.zf { pc = 0x1116ad34; continue; }
  pc = 0x1116ad41; continue;
 }
 0x1116ad41 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x1116ad91; continue; }
  pc = 0x1116ad47; continue;
 }
 0x1116ad47 => {
  { cpu.sub32(cpu.r32(0x18u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x1116ad57; continue; }
  pc = 0x1116ad4d; continue;
 }
 0x1116ad4d => {
  { cpu.sub8((cpu.edx as u8), 0x20u8); }
  if cpu.zf { pc = 0x1116ad91; continue; }
  pc = 0x1116ad52; continue;
 }
 0x1116ad52 => {
  { cpu.sub8((cpu.edx as u8), 0x9u8); }
  if cpu.zf { pc = 0x1116ad91; continue; }
  pc = 0x1116ad57; continue;
 }
 0x1116ad57 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x1116ad8b; continue; }
  pc = 0x1116ad5d; continue;
 }
 0x1116ad5d => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1116ad7a; continue; }
  pc = 0x1116ad61; continue;
 }
 0x1116ad61 => {
  { let v: u32 = (cpu.edx as u8) as u32; cpu.ebx = v; }
  { cpu.and8(cpu.r8(0x11187441u32.wrapping_add(cpu.ebx)), 0x4u8); }
  if cpu.zf { pc = 0x1116ad73; continue; }
  pc = 0x1116ad6d; continue;
 }
 0x1116ad6d => {
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1116ad73; continue;
 }
 0x1116ad73 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x1116ad89; continue;
 }
 0x1116ad7a => {
  { let v: u32 = (cpu.edx as u8) as u32; cpu.edx = v; }
  { cpu.and8(cpu.r8(0x11187441u32.wrapping_add(cpu.edx)), 0x4u8); }
  if cpu.zf { pc = 0x1116ad89; continue; }
  pc = 0x1116ad86; continue;
 }
 0x1116ad86 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1116ad89; continue;
 }
 0x1116ad89 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1116ad8b; continue;
 }
 0x1116ad8b => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x1116ace9; continue;
 }
 0x1116ad91 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1116ad99; continue; }
  pc = 0x1116ad95; continue;
 }
 0x1116ad95 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) & 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x1116ad99; continue;
 }
 0x1116ad99 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1116acb7; continue;
 }
 0x1116ada0 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x1116ada7; continue; }
  pc = 0x1116ada4; continue;
 }
 0x1116ada4 => {
  { let v: u32 = cpu.and32(cpu.r32(0x0u32.wrapping_add(cpu.edi)), 0x0u32); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x1116ada7; continue;
 }
 0x1116ada7 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.eax))); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116adb1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116adb1); }
 let mut pc: u32 = 0x1116adb1;
 loop { match pc {
 0x1116adb1 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1118701cu32); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1117511cu32); cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if !cpu.zf { pc = 0x1116adff; continue; }
  pc = 0x1116adcc; continue;
 }
 0x1116adcc => {
  let t = cpu.ebp; cpu.push(0x1116adce); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x1116ade0; continue; }
  pc = 0x1116add4; continue;
 }
 0x1116add4 => {
  { let v: u32 = 0x1u32; cpu.w32(0x1118701cu32, v); }
  pc = 0x1116ae08; continue;
 }
 0x1116ade0 => {
  let t = cpu.r32(0x11175118u32); cpu.push(0x1116ade6); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x1116aeda; continue; }
  pc = 0x1116adf0; continue;
 }
 0x1116adf0 => {
  { let v: u32 = 0x2u32; cpu.w32(0x1118701cu32, v); }
  pc = 0x1116ae8e; continue;
 }
 0x1116adff => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x1116ae89; continue; }
  pc = 0x1116ae08; continue;
 }
 0x1116ae08 => {
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if !cpu.zf { pc = 0x1116ae18; continue; }
  pc = 0x1116ae0c; continue;
 }
 0x1116ae0c => {
  let t = cpu.ebp; cpu.push(0x1116ae0e); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x1116aeda; continue; }
  pc = 0x1116ae18; continue;
 }
 0x1116ae18 => {
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.esi)), (cpu.ebx as u16)); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  if cpu.zf { pc = 0x1116ae2d; continue; }
  pc = 0x1116ae1f; continue;
 }
 0x1116ae1f => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.eax)), (cpu.ebx as u16)); }
  if !cpu.zf { pc = 0x1116ae1f; continue; }
  pc = 0x1116ae26; continue;
 }
 0x1116ae26 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.eax)), (cpu.ebx as u16)); }
  if !cpu.zf { pc = 0x1116ae1f; continue; }
  pc = 0x1116ae2d; continue;
 }
 0x1116ae2d => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x111750d0u32); cpu.edi = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 1u32); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  let t = cpu.edi; cpu.push(0x1116ae46); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { cpu.sub32(cpu.ebp, cpu.ebx); }
  if cpu.zf { pc = 0x1116ae7e; continue; }
  pc = 0x1116ae4c; continue;
 }
 0x1116ae4c => {
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x1116ae52); f_111631dd(cpu);
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x1116ae7e; continue; }
  pc = 0x1116ae5b; continue;
 }
 0x1116ae5b => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x1116ae68); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1116ae7a; continue; }
  pc = 0x1116ae6c; continue;
 }
 0x1116ae6c => {
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x1116ae75); f_11163251(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x1116ae7a; continue;
 }
 0x1116ae7a => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  pc = 0x1116ae7e; continue;
 }
 0x1116ae7e => {
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x11175114u32); cpu.push(0x1116ae85); cpu.call(t);
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  pc = 0x1116aedc; continue;
 }
 0x1116ae89 => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x1116aeda; continue; }
  pc = 0x1116ae8e; continue;
 }
 0x1116ae8e => {
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if !cpu.zf { pc = 0x1116ae9e; continue; }
  pc = 0x1116ae92; continue;
 }
 0x1116ae92 => {
  let t = cpu.r32(0x11175118u32); cpu.push(0x1116ae98); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x1116aeda; continue; }
  pc = 0x1116ae9e; continue;
 }
 0x1116ae9e => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edi)), (cpu.ebx as u8)); }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  if cpu.zf { pc = 0x1116aeae; continue; }
  pc = 0x1116aea4; continue;
 }
 0x1116aea4 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x1116aea4; continue; }
  pc = 0x1116aea9; continue;
 }
 0x1116aea9 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x1116aea4; continue; }
  pc = 0x1116aeae; continue;
 }
 0x1116aeae => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edi); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x1116aeb9); f_111631dd(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if !cpu.zf { pc = 0x1116aec4; continue; }
  pc = 0x1116aec0; continue;
 }
 0x1116aec0 => {
  { let v: u32 = cpu.xor32(cpu.esi, cpu.esi); cpu.esi = v; }
  pc = 0x1116aecf; continue;
 }
 0x1116aec4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1116aecc); f_11167610(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  pc = 0x1116aecf; continue;
 }
 0x1116aecf => {
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0x11175110u32); cpu.push(0x1116aed6); cpu.call(t);
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x1116aedc; continue;
 }
 0x1116aeda => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1116aedc; continue;
 }
 0x1116aedc => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116aee3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116aee3); }
 let mut pc: u32 = 0x1116aee3;
 loop { match pc {
 0x1116aee3 => {
  { let v: u32 = cpu.r32(0x11186d64u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if cpu.zf { pc = 0x1116aefa; continue; }
  pc = 0x1116aeed; continue;
 }
 0x1116aeed => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1116af1b; continue; }
  pc = 0x1116aef1; continue;
 }
 0x1116aef1 => {
  { cpu.sub32(cpu.r32(0x11186d68u32), 0x1u32); }
  if !cpu.zf { pc = 0x1116af1b; continue; }
  pc = 0x1116aefa; continue;
 }
 0x1116aefa => {
  { let v = 0xfcu32; cpu.push(v); }
  cpu.push(0x1116af04); f_1116af1c(cpu);
  { let v: u32 = cpu.r32(0x11187020u32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1116af10; continue; }
  pc = 0x1116af0e; continue;
 }
 0x1116af0e => {
  let t = cpu.eax; cpu.push(0x1116af10); cpu.call(t);
  pc = 0x1116af10; continue;
 }
 0x1116af10 => {
  { let v = 0xffu32; cpu.push(v); }
  cpu.push(0x1116af1a); f_1116af1c(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1116af1b; continue;
 }
 0x1116af1b => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116af1c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116af1c); }
 let mut pc: u32 = 0x1116af1c;
 loop { match pc {
 0x1116af1c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x1a4u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = 0x11184460u32; cpu.eax = v; }
  pc = 0x1116af2f; continue;
 }
 0x1116af2f => {
  { cpu.sub32(cpu.edx, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x1116af3e; continue; }
  pc = 0x1116af33; continue;
 }
 0x1116af33 => {
  { let v: u32 = cpu.eax.wrapping_add(0x8u32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, 0x111844f0u32); }
  if (cpu.sf != cpu.of) { pc = 0x1116af2f; continue; }
  pc = 0x1116af3e; continue;
 }
 0x1116af3e => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 3u32); cpu.esi = v; }
  { cpu.sub32(cpu.edx, cpu.r32(0x11184460u32.wrapping_add(cpu.esi))); }
  if !cpu.zf { pc = 0x1116b06c; continue; }
  pc = 0x1116af50; continue;
 }
 0x1116af50 => {
  { let v: u32 = cpu.r32(0x11186d64u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if cpu.zf { pc = 0x1116b046; continue; }
  pc = 0x1116af5e; continue;
 }
 0x1116af5e => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1116af6f; continue; }
  pc = 0x1116af62; continue;
 }
 0x1116af62 => {
  { cpu.sub32(cpu.r32(0x11186d68u32), 0x1u32); }
  if cpu.zf { pc = 0x1116b046; continue; }
  pc = 0x1116af6f; continue;
 }
 0x1116af6f => {
  { cpu.sub32(cpu.edx, 0xfcu32); }
  if cpu.zf { pc = 0x1116b06c; continue; }
  pc = 0x1116af7b; continue;
 }
 0x1116af7b => {
  { let v: u32 = 0xfffffe5cu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  let t = cpu.r32(0x1117510cu32); cpu.push(0x1116af8f); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1116afa6; continue; }
  pc = 0x1116af93; continue;
 }
 0x1116af93 => {
  { let v: u32 = 0xfffffe5cu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x111784a8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116afa4); f_11167520(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1116afa6; continue;
 }
 0x1116afa6 => {
  { let v: u32 = 0xfffffe5cu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffe5cu32.wrapping_add(cpu.ebp); cpu.edi = v; }
  cpu.push(0x1116afb9); f_11167410(cpu);
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, 0x3cu32); }
  if (cpu.cf || cpu.zf) { pc = 0x1116afe9; continue; }
  pc = 0x1116afc0; continue;
 }
 0x1116afc0 => {
  { let v: u32 = 0xfffffe5cu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116afcc); f_11167410(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = 0xfffffe5cu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(0x3bu32); cpu.eax = v; }
  { let v = 0x3u32; cpu.push(v); }
  { let v: u32 = cpu.edi.wrapping_add(cpu.eax); cpu.edi = v; }
  { let v = 0x111784a4u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1116afe6); f_11161270(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x1116afe9; continue;
 }
 0x1116afe9 => {
  { let v: u32 = 0xffffff60u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x11178488u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116affa); f_11167520(cpu);
  { let v: u32 = 0xffffff60u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116b007); f_11167530(cpu);
  { let v: u32 = 0xffffff60u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x11178484u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116b018); f_11167530(cpu);
  { let v = cpu.r32(0x11184464u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v: u32 = 0xffffff60u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116b02a); f_11167530(cpu);
  { let v = 0x12010u32; cpu.push(v); }
  { let v: u32 = 0xffffff60u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x1117845cu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116b040); f_1116d2da(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x1116b06c; continue;
 }
 0x1116b046 => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = 0x11184464u32.wrapping_add(cpu.esi); cpu.esi = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x1116b059); f_11167410(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = 0xfffffff4u32; cpu.push(v); }
  let t = cpu.r32(0x11175100u32); cpu.push(0x1116b065); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175050u32); cpu.push(0x1116b06c); cpu.call(t);
  pc = 0x1116b06c; continue;
 }
 0x1116b06c => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116b06f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116b06f); }
 let mut pc: u32 = 0x1116b06f;
 loop { match pc {
 0x1116b06f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  {  }
  { let v = cpu.fpu_control; cpu.w16(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1116b080); f_1116b0ba(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = !cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esi & cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax & cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.esi, cpu.eax); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1116b097); f_1116b14c(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.fpu_control = cpu.r16(0xcu32.wrapping_add(cpu.ebp)); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116b0a4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116b0a4); }
 let mut pc: u32 = 0x1116b0a4;
 loop { match pc {
 0x1116b0a4 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, 0xfff7ffffu32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x1116b0b7); f_1116b06f(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116b0ba(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116b0ba); }
 let mut pc: u32 = 0x1116b0ba;
 loop { match pc {
 0x1116b0ba => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { cpu.and8((cpu.ebx as u8), 0x1u8); }
  { let v = cpu.edi; cpu.push(v); }
  if cpu.zf { pc = 0x1116b0cb; continue; }
  pc = 0x1116b0c8; continue;
 }
 0x1116b0c8 => {
  { let v = 0x10u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x1116b0cb; continue;
 }
 0x1116b0cb => {
  { cpu.and8((cpu.ebx as u8), 0x4u8); }
  if cpu.zf { pc = 0x1116b0d2; continue; }
  pc = 0x1116b0d0; continue;
 }
 0x1116b0d0 => {
  { let v: u8 = (cpu.eax as u8) | 0x8u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x1116b0d2; continue;
 }
 0x1116b0d2 => {
  { cpu.and8((cpu.ebx as u8), 0x8u8); }
  if cpu.zf { pc = 0x1116b0d9; continue; }
  pc = 0x1116b0d7; continue;
 }
 0x1116b0d7 => {
  { let v: u8 = (cpu.eax as u8) | 0x4u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x1116b0d9; continue;
 }
 0x1116b0d9 => {
  { cpu.and8((cpu.ebx as u8), 0x10u8); }
  if cpu.zf { pc = 0x1116b0e0; continue; }
  pc = 0x1116b0de; continue;
 }
 0x1116b0de => {
  { let v: u8 = (cpu.eax as u8) | 0x2u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x1116b0e0; continue;
 }
 0x1116b0e0 => {
  { cpu.and8((cpu.ebx as u8), 0x20u8); }
  if cpu.zf { pc = 0x1116b0e7; continue; }
  pc = 0x1116b0e5; continue;
 }
 0x1116b0e5 => {
  { let v: u8 = (cpu.eax as u8) | 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x1116b0e7; continue;
 }
 0x1116b0e7 => {
  { cpu.and8((cpu.ebx as u8), 0x2u8); }
  if cpu.zf { pc = 0x1116b0f1; continue; }
  pc = 0x1116b0ec; continue;
 }
 0x1116b0ec => {
  { let v: u32 = cpu.eax | 0x80000u32; cpu.eax = v; }
  pc = 0x1116b0f1; continue;
 }
 0x1116b0f1 => {
  { let v: u32 = (cpu.ebx as u16) as u32; cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = 0xc00u32; cpu.esi = v; }
  { let v: u32 = 0x300u32; cpu.edi = v; }
  { let v: u32 = cpu.and32(cpu.edx, cpu.esi); cpu.edx = v; }
  { let v: u32 = 0x200u32; cpu.ebp = v; }
  if cpu.zf { pc = 0x1116b129; continue; }
  pc = 0x1116b10a; continue;
 }
 0x1116b10a => {
  { cpu.sub32(cpu.edx, 0x400u32); }
  if cpu.zf { pc = 0x1116b126; continue; }
  pc = 0x1116b112; continue;
 }
 0x1116b112 => {
  { cpu.sub32(cpu.edx, 0x800u32); }
  if cpu.zf { pc = 0x1116b122; continue; }
  pc = 0x1116b11a; continue;
 }
 0x1116b11a => {
  { cpu.sub32(cpu.edx, cpu.esi); }
  if !cpu.zf { pc = 0x1116b129; continue; }
  pc = 0x1116b11e; continue;
 }
 0x1116b11e => {
  { let v: u32 = cpu.eax | cpu.edi; cpu.eax = v; }
  pc = 0x1116b129; continue;
 }
 0x1116b122 => {
  { let v: u32 = cpu.eax | cpu.ebp; cpu.eax = v; }
  pc = 0x1116b129; continue;
 }
 0x1116b126 => {
  { let v: u8 = ((cpu.eax >> 8) as u8) | 0x1u8; cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  pc = 0x1116b129; continue;
 }
 0x1116b129 => {
  { let v: u32 = cpu.and32(cpu.ecx, cpu.edi); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  if cpu.zf { pc = 0x1116b139; continue; }
  pc = 0x1116b12e; continue;
 }
 0x1116b12e => {
  { cpu.sub32(cpu.ecx, cpu.ebp); }
  if !cpu.zf { pc = 0x1116b13e; continue; }
  pc = 0x1116b132; continue;
 }
 0x1116b132 => {
  { let v: u32 = cpu.eax | 0x10000u32; cpu.eax = v; }
  pc = 0x1116b13e; continue;
 }
 0x1116b139 => {
  { let v: u32 = cpu.eax | 0x20000u32; cpu.eax = v; }
  pc = 0x1116b13e; continue;
 }
 0x1116b13e => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { cpu.and8(((cpu.ebx >> 8) as u8), 0x10u8); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  if cpu.zf { pc = 0x1116b14b; continue; }
  pc = 0x1116b146; continue;
 }
 0x1116b146 => {
  { let v: u32 = cpu.or32(cpu.eax, 0x40000u32); cpu.eax = v; }
  pc = 0x1116b14b; continue;
 }
 0x1116b14b => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116b14c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116b14c); }
 let mut pc: u32 = 0x1116b14c;
 loop { match pc {
 0x1116b14c => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.and8((cpu.ebx as u8), 0x10u8); }
  if cpu.zf { pc = 0x1116b15c; continue; }
  pc = 0x1116b159; continue;
 }
 0x1116b159 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x1116b15c; continue;
 }
 0x1116b15c => {
  { cpu.and8((cpu.ebx as u8), 0x8u8); }
  if cpu.zf { pc = 0x1116b163; continue; }
  pc = 0x1116b161; continue;
 }
 0x1116b161 => {
  { let v: u8 = (cpu.eax as u8) | 0x4u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x1116b163; continue;
 }
 0x1116b163 => {
  { cpu.and8((cpu.ebx as u8), 0x4u8); }
  if cpu.zf { pc = 0x1116b16a; continue; }
  pc = 0x1116b168; continue;
 }
 0x1116b168 => {
  { let v: u8 = (cpu.eax as u8) | 0x8u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x1116b16a; continue;
 }
 0x1116b16a => {
  { cpu.and8((cpu.ebx as u8), 0x2u8); }
  if cpu.zf { pc = 0x1116b171; continue; }
  pc = 0x1116b16f; continue;
 }
 0x1116b16f => {
  { let v: u8 = (cpu.eax as u8) | 0x10u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x1116b171; continue;
 }
 0x1116b171 => {
  { cpu.and8((cpu.ebx as u8), 0x1u8); }
  if cpu.zf { pc = 0x1116b178; continue; }
  pc = 0x1116b176; continue;
 }
 0x1116b176 => {
  { let v: u8 = (cpu.eax as u8) | 0x20u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x1116b178; continue;
 }
 0x1116b178 => {
  { cpu.and32(cpu.ebx, 0x80000u32); }
  if cpu.zf { pc = 0x1116b182; continue; }
  pc = 0x1116b180; continue;
 }
 0x1116b180 => {
  { let v: u8 = (cpu.eax as u8) | 0x2u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x1116b182; continue;
 }
 0x1116b182 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = 0x300u32; cpu.edx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, cpu.edx); cpu.ecx = v; }
  { let v: u32 = 0x200u32; cpu.esi = v; }
  if cpu.zf { pc = 0x1116b1af; continue; }
  pc = 0x1116b192; continue;
 }
 0x1116b192 => {
  { cpu.sub32(cpu.ecx, 0x100u32); }
  if cpu.zf { pc = 0x1116b1ac; continue; }
  pc = 0x1116b19a; continue;
 }
 0x1116b19a => {
  { cpu.sub32(cpu.ecx, cpu.esi); }
  if cpu.zf { pc = 0x1116b1a7; continue; }
  pc = 0x1116b19e; continue;
 }
 0x1116b19e => {
  { cpu.sub32(cpu.ecx, cpu.edx); }
  if !cpu.zf { pc = 0x1116b1af; continue; }
  pc = 0x1116b1a2; continue;
 }
 0x1116b1a2 => {
  { let v: u8 = ((cpu.eax >> 8) as u8) | 0xcu8; cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  pc = 0x1116b1af; continue;
 }
 0x1116b1a7 => {
  { let v: u8 = ((cpu.eax >> 8) as u8) | 0x8u8; cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  pc = 0x1116b1af; continue;
 }
 0x1116b1ac => {
  { let v: u8 = ((cpu.eax >> 8) as u8) | 0x4u8; cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  pc = 0x1116b1af; continue;
 }
 0x1116b1af => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x30000u32); cpu.ecx = v; }
  if cpu.zf { pc = 0x1116b1c5; continue; }
  pc = 0x1116b1b9; continue;
 }
 0x1116b1b9 => {
  { cpu.sub32(cpu.ecx, 0x10000u32); }
  if !cpu.zf { pc = 0x1116b1c7; continue; }
  pc = 0x1116b1c1; continue;
 }
 0x1116b1c1 => {
  { let v: u32 = cpu.eax | cpu.esi; cpu.eax = v; }
  pc = 0x1116b1c7; continue;
 }
 0x1116b1c5 => {
  { let v: u32 = cpu.eax | cpu.edx; cpu.eax = v; }
  pc = 0x1116b1c7; continue;
 }
 0x1116b1c7 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.and32(cpu.ebx, 0x40000u32); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  if cpu.zf { pc = 0x1116b1d4; continue; }
  pc = 0x1116b1d1; continue;
 }
 0x1116b1d1 => {
  { let v: u8 = cpu.or8(((cpu.eax >> 8) as u8), 0x10u8); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  pc = 0x1116b1d4; continue;
 }
 0x1116b1d4 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116b1d5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116b1d5); }
 let mut pc: u32 = 0x1116b1d5;
 loop { match pc {
 0x1116b1d5 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x20u32; cpu.push(v); }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v = 0x1fu32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.edx); cpu.ecx = v; }
  { let v: u32 = cpu.edx | 0xffffffffu32; cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, (cpu.ecx & 0xff)); cpu.edx = v; }
  { let v: u32 = !cpu.edx; cpu.edx = v; }
  { cpu.and32(cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))), cpu.edx); }
  if !cpu.zf { pc = 0x1116b21a; continue; }
  pc = 0x1116b1fe; continue;
 }
 0x1116b1fe => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x3u32); }
  if (cpu.sf == cpu.of) { pc = 0x1116b215; continue; }
  pc = 0x1116b204; continue;
 }
 0x1116b204 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.eax = v; }
  pc = 0x1116b207; continue;
 }
 0x1116b207 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x0u32); }
  if !cpu.zf { pc = 0x1116b21a; continue; }
  pc = 0x1116b20c; continue;
 }
 0x1116b20c => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { cpu.sub32(cpu.esi, 0x3u32); }
  if (cpu.sf != cpu.of) { pc = 0x1116b207; continue; }
  pc = 0x1116b215; continue;
 }
 0x1116b215 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116b21a => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116b21e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116b21e); }
 let mut pc: u32 = 0x1116b21e;
 loop { match pc {
 0x1116b21e => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x20u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x1fu32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.edx); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, (cpu.ecx & 0xff)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.push(v); }
  cpu.push(0x1116b24e); f_1116d363(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  if cpu.sf { pc = 0x1116b270; continue; }
  pc = 0x1116b254; continue;
 }
 0x1116b254 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.edi = v; }
  pc = 0x1116b257; continue;
 }
 0x1116b257 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1116b270; continue; }
  pc = 0x1116b25b; continue;
 }
 0x1116b25b => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.push(v); }
  cpu.push(0x1116b265); f_1116d363(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(0x4u32); cpu.edi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.sf == cpu.of) { pc = 0x1116b257; continue; }
  pc = 0x1116b270; continue;
 }
 0x1116b270 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116b274(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116b274); }
 let mut pc: u32 = 0x1116b274;
 loop { match pc {
 0x1116b274 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.eax); cpu.edi = v; }
  { let v = 0x20u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x1u32.wrapping_add(cpu.edi); cpu.ebx = v; }
  { let v = 0x20u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v = 0x1fu32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.esi; cpu.idiv32(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.edx); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, (cpu.ecx & 0xff)); cpu.edx = v; }
  { cpu.and32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), cpu.edx); }
  if cpu.zf { pc = 0x1116b2d8; continue; }
  pc = 0x1116b2b7; continue;
 }
 0x1116b2b7 => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1116b2c1); f_1116b1d5(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x1116b2d5; continue; }
  pc = 0x1116b2c7; continue;
 }
 0x1116b2c7 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1116b2d0); f_1116b21e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1116b2d5; continue;
 }
 0x1116b2d5 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x1116b2d8; continue;
 }
 0x1116b2d8 => {
  { let v: u32 = cpu.edx | 0xffffffffu32; cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, (cpu.ecx & 0xff)); cpu.edx = v; }
  { let v = 0x3u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)) & cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (cpu.sf == cpu.of) { pc = 0x1116b2f8; continue; }
  pc = 0x1116b2ec; continue;
 }
 0x1116b2ec => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.eax); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { cpu.stos(4, true); }
  pc = 0x1116b2f8; continue;
 }
 0x1116b2f8 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116b300(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116b300); }
 let mut pc: u32 = 0x1116b300;
 loop { match pc {
 0x1116b300 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x3u32; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  pc = 0x1116b30e; continue;
 }
 0x1116b30e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.add32(cpu.eax, 0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  if !cpu.zf { pc = 0x1116b30e; continue; }
  pc = 0x1116b319; continue;
 }
 0x1116b319 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116b31b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116b31b); }
 let mut pc: u32 = 0x1116b31b;
 loop { match pc {
 0x1116b31b => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { cpu.stos(4, false); }
  { cpu.stos(4, false); }
  { cpu.stos(4, false); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116b327(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116b327); }
 let mut pc: u32 = 0x1116b327;
 loop { match pc {
 0x1116b327 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x1116b32d; continue;
 }
 0x1116b32d => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x0u32); }
  if !cpu.zf { pc = 0x1116b33f; continue; }
  pc = 0x1116b332; continue;
 }
 0x1116b332 => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { cpu.sub32(cpu.ecx, 0x3u32); }
  if (cpu.sf != cpu.of) { pc = 0x1116b32d; continue; }
  pc = 0x1116b33b; continue;
 }
 0x1116b33b => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116b33f => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116b342(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116b342); }
 let mut pc: u32 = 0x1116b342;
 loop { match pc {
 0x1116b342 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x20u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.esi | 0xffffffffu32; cpu.esi = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = 0x3u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.esi, (cpu.ecx & 0xff)); cpu.esi = v; }
  { let v: u32 = cpu.ebx.wrapping_sub(cpu.edx); cpu.ebx = v; }
  { let v: u32 = !cpu.esi; cpu.esi = v; }
  pc = 0x1116b378; continue;
 }
 0x1116b378 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.eax, (cpu.ecx & 0xff)); cpu.eax = v; }
  { let v: u32 = cpu.eax | cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.shl32(cpu.eax, (cpu.ecx & 0xff)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x1116b378; continue; }
  pc = 0x1116b39c; continue;
 }
 0x1116b39c => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v = 0x8u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 2u32); cpu.esi = v; }
  pc = 0x1116b3aa; continue;
 }
 0x1116b3aa => {
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if (cpu.sf != cpu.of) { pc = 0x1116b3bd; continue; }
  pc = 0x1116b3ae; continue;
 }
 0x1116b3ae => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(1))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(1)), v); }
  pc = 0x1116b3c4; continue;
 }
 0x1116b3bd => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1))) & 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  pc = 0x1116b3c4; continue;
 }
 0x1116b3c4 => {
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.sub32(cpu.ecx, 0x4u32); cpu.ecx = v; }
  if !cpu.sf { pc = 0x1116b3aa; continue; }
  pc = 0x1116b3ca; continue;
 }
 0x1116b3ca => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116b3cf(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116b3cf); }
 let mut pc: u32 = 0x1116b3cf;
 loop { match pc {
 0x1116b3cf => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r16(0xau32.wrapping_add(cpu.eax)) as u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.ecx & 0x8000u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x6u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x2u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r16(0x0u32.wrapping_add(cpu.eax)) as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.ebx & 0x7fffu32; cpu.ebx = v; }
  { let v: u32 = cpu.ebx.wrapping_sub(0x3fffu32); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { cpu.sub32(cpu.ebx, 0xffffc001u32); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x1116b43c; continue; }
  pc = 0x1116b416; continue;
 }
 0x1116b416 => {
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116b421); f_1116b327(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x1116b4fb; continue; }
  pc = 0x1116b42a; continue;
 }
 0x1116b42a => {
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116b433); f_1116b31b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1116b434; continue;
 }
 0x1116b434 => {
  { let v = 0x2u32; cpu.push(v); }
  pc = 0x1116b436; continue;
 }
 0x1116b436 => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x1116b4fd; continue;
 }
 0x1116b43c => {
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116b449); f_1116b300(cpu);
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.push(v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116b455); f_1116b274(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1116b45d; continue; }
  pc = 0x1116b45c; continue;
 }
 0x1116b45c => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  pc = 0x1116b45d; continue;
 }
 0x1116b45d => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.r32(0x8u32.wrapping_add(cpu.edi))); cpu.ecx = v; }
  { cpu.sub32(cpu.ebx, cpu.ecx); }
  if (cpu.sf == cpu.of) { pc = 0x1116b475; continue; }
  pc = 0x1116b469; continue;
 }
 0x1116b469 => {
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116b472); f_1116b31b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1116b4b1; continue;
 }
 0x1116b475 => {
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1116b4b8; continue; }
  pc = 0x1116b479; continue;
 }
 0x1116b479 => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116b48a); f_1116b300(cpu);
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116b494); f_1116b342(cpu);
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.push(v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116b4a0); f_1116b274(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116b4ae); f_1116b342(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x20u32); cpu.esp = v; }
  pc = 0x1116b4b1; continue;
 }
 0x1116b4b1 => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x1116b434; continue;
 }
 0x1116b4b8 => {
  { cpu.sub32(cpu.ebx, cpu.r32(0x0u32.wrapping_add(cpu.edi))); }
  if (cpu.sf != cpu.of) { pc = 0x1116b4e4; continue; }
  pc = 0x1116b4bc; continue;
 }
 0x1116b4bc => {
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116b4c5); f_1116b31b(cpu);
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.push(v); }
  { let v: u8 = cpu.r8(0xfffffff7u32.wrapping_add(cpu.ebp)) | 0x80u8; cpu.w8(0xfffffff7u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116b4d5); f_1116b342(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.edi))); cpu.esi = v; }
  { let v = 0x1u32; cpu.push(v); }
  pc = 0x1116b436; continue;
 }
 0x1116b4e4 => {
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u8 = cpu.r8(0xfffffff7u32.wrapping_add(cpu.ebp)) & 0x7fu8; cpu.w8(0xfffffff7u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi.wrapping_add(cpu.ebx); cpu.esi = v; }
  cpu.push(0x1116b4f9); f_1116b342(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1116b4fb; continue;
 }
 0x1116b4fb => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x1116b4fd; continue;
 }
 0x1116b4fd => {
  { let v = 0x1fu32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.r32(0xcu32.wrapping_add(cpu.edi))); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.edi)); cpu.edi = v; }
  { let v: u32 = cpu.shl32(cpu.esi, (cpu.ecx & 0xff)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.neg32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.sbb32(cpu.ecx, cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x80000000u32; cpu.ecx = v; }
  { let v: u32 = cpu.esi | cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.esi | cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { cpu.sub32(cpu.edi, 0x40u32); }
  if !cpu.zf { pc = 0x1116b52c; continue; }
  pc = 0x1116b51f; continue;
 }
 0x1116b51f => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1116b536; continue;
 }
 0x1116b52c => {
  { cpu.sub32(cpu.edi, 0x20u32); }
  if !cpu.zf { pc = 0x1116b536; continue; }
  pc = 0x1116b531; continue;
 }
 0x1116b531 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1116b536; continue;
 }
 0x1116b536 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116b53b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116b53b); }
 let mut pc: u32 = 0x1116b53b;
 loop { match pc {
 0x1116b53b => {
  { let v = 0x111844f0u32; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x1116b54d); f_1116b3cf(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116b551(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116b551); }
 let mut pc: u32 = 0x1116b551;
 loop { match pc {
 0x1116b551 => {
  { let v = 0x11184508u32; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x1116b563); f_1116b3cf(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116b567(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116b567); }
 let mut pc: u32 = 0x1116b567;
 loop { match pc {
 0x1116b567 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116b583); f_1116c55d(cpu);
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116b58f); f_1116b53b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x24u32); cpu.esp = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116b594(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116b594); }
 let mut pc: u32 = 0x1116b594;
 loop { match pc {
 0x1116b594 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116b5b0); f_1116c55d(cpu);
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116b5bc); f_1116b551(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x24u32); cpu.esp = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116b5c1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116b5c1); }
 let mut pc: u32 = 0x1116b5c1;
 loop { match pc {
 0x1116b5c1 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x1u32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v: u8 = 0x30u8; cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1116b5fe; continue; }
  pc = 0x1116b5df; continue;
 }
 0x1116b5df => {
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x1116b5e4; continue;
 }
 0x1116b5e4 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x1116b5f0; continue; }
  pc = 0x1116b5ea; continue;
 }
 0x1116b5ea => {
  { let v: u32 = (cpu.edx as u8) as i8 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  pc = 0x1116b5f3; continue;
 }
 0x1116b5f0 => {
  { let v = 0x30u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  pc = 0x1116b5f3; continue;
 }
 0x1116b5f3 => {
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0x8u32.wrapping_add(cpu.ebp))); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x1116b5e4; continue; }
  pc = 0x1116b5fb; continue;
 }
 0x1116b5fb => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  pc = 0x1116b5fe; continue;
 }
 0x1116b5fe => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) & 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if (cpu.sf != cpu.of) { pc = 0x1116b617; continue; }
  pc = 0x1116b605; continue;
 }
 0x1116b605 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), 0x35u8); }
  if (cpu.sf != cpu.of) { pc = 0x1116b617; continue; }
  pc = 0x1116b60a; continue;
 }
 0x1116b60a => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x39u8); }
  if !cpu.zf { pc = 0x1116b615; continue; }
  pc = 0x1116b610; continue;
 }
 0x1116b610 => {
  { let v: u8 = 0x30u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1116b60a; continue;
 }
 0x1116b615 => {
  { let v: u8 = cpu.inc8(cpu.r8(0x0u32.wrapping_add(cpu.eax))); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1116b617; continue;
 }
 0x1116b617 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.esi)), 0x31u8); }
  if !cpu.zf { pc = 0x1116b621; continue; }
  pc = 0x1116b61c; continue;
 }
 0x1116b61c => {
  { let v: u32 = cpu.inc32(cpu.r32(0x4u32.wrapping_add(cpu.edx))); cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  pc = 0x1116b633; continue;
 }
 0x1116b621 => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1116b627); f_11167410(cpu);
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1116b630); f_11161c50(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  pc = 0x1116b633; continue;
 }
 0x1116b633 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116b638(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116b638); }
 let mut pc: u32 = 0x1116b638;
 loop { match pc {
 0x1116b638 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116b64d); f_1116b69c(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = 0x11187028u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x11u32; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.edi = v; }
  { cpu.movs(4, false); }
  { cpu.movs(4, false); }
  { cpu.movs(2, false); }
  cpu.push(0x1116b669); f_1116d504(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x11187050u32, v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  { let v: u32 = cpu.r8(0x1118702au32) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x11187048u32, v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.r16(0x11187028u32) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1118704cu32, v); }
  { let v: u32 = 0x1118702cu32; cpu.w32(0x11187054u32, v); }
  { let v: u32 = 0x11187048u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116b69c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116b69c); }
 let mut pc: u32 = 0x1116b69c;
 loop { match pc {
 0x1116b69c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u16 = cpu.r16(0x6u32.wrapping_add(cpu.edx)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u32 = 0x7ffu32; cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0x8000u32; cpu.eax = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 4u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = (cpu.ecx as u16) as u32; cpu.ebx = v; }
  { let v: u32 = 0x80000000u32; cpu.esi = v; }
  { let v: u32 = cpu.eax & 0xfffffu32; cpu.eax = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x1116b6ea; continue; }
  pc = 0x1116b6d7; continue;
 }
 0x1116b6d7 => {
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if cpu.zf { pc = 0x1116b6e3; continue; }
  pc = 0x1116b6db; continue;
 }
 0x1116b6db => {
  { let v: u32 = 0x3c00u32.wrapping_add(cpu.ecx); cpu.edi = v; }
  pc = 0x1116b70b; continue;
 }
 0x1116b6e3 => {
  { let v: u32 = 0x7fffu32; cpu.edi = v; }
  pc = 0x1116b70b; continue;
 }
 0x1116b6ea => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if !cpu.zf { pc = 0x1116b702; continue; }
  pc = 0x1116b6f0; continue;
 }
 0x1116b6f0 => {
  { cpu.sub32(cpu.edx, cpu.ebx); }
  if !cpu.zf { pc = 0x1116b702; continue; }
  pc = 0x1116b6f4; continue;
 }
 0x1116b6f4 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x8u32.wrapping_add(cpu.eax), v); }
  pc = 0x1116b74d; continue;
 }
 0x1116b702 => {
  { let v: u32 = 0x3c01u32.wrapping_add(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116b70b; continue;
 }
 0x1116b70b => {
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 21u32); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 11u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx | cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx | cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 11u32); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1116b723; continue;
 }
 0x1116b723 => {
  { cpu.and32(cpu.esi, cpu.ecx); }
  if !cpu.zf { pc = 0x1116b744; continue; }
  pc = 0x1116b727; continue;
 }
 0x1116b727 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  { let v: u32 = cpu.shr32(cpu.ebx, 31u32); cpu.ebx = v; }
  { let v: u32 = cpu.ebx | cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.edx.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edi.wrapping_add(0xffffu32); cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  pc = 0x1116b723; continue;
 }
 0x1116b744 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.or32(cpu.ecx, cpu.edi); cpu.ecx = v; }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0x8u32.wrapping_add(cpu.eax), v); }
  pc = 0x1116b74d; continue;
 }
 0x1116b74d => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116b760(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116b760); }
 let mut pc: u32 = 0x1116b760;
 loop { match pc {
 0x1116b760 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x1116b7b3; continue; }
  pc = 0x1116b76c; continue;
 }
 0x1116b76c => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x8u32.wrapping_add(cpu.esp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { cpu.sub32(cpu.edx, 0x4u32); }
  if cpu.cf { pc = 0x1116b7a7; continue; }
  pc = 0x1116b77a; continue;
 }
 0x1116b77a => {
  { let v: u32 = cpu.neg32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  if cpu.zf { pc = 0x1116b789; continue; }
  pc = 0x1116b781; continue;
 }
 0x1116b781 => {
  { let v: u32 = cpu.edx.wrapping_sub(cpu.ecx); cpu.edx = v; }
  pc = 0x1116b783; continue;
 }
 0x1116b783 => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { pc = 0x1116b783; continue; }
  pc = 0x1116b789; continue;
 }
 0x1116b789 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 8u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.edx & 0x3u32; cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  if cpu.zf { pc = 0x1116b7a7; continue; }
  pc = 0x1116b7a1; continue;
 }
 0x1116b7a1 => {
  { cpu.stos(4, true); }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x1116b7ad; continue; }
  pc = 0x1116b7a7; continue;
 }
 0x1116b7a7 => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  if !cpu.zf { pc = 0x1116b7a7; continue; }
  pc = 0x1116b7ad; continue;
 }
 0x1116b7ad => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116b7b3 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116b7b8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116b7b8); }
 let mut pc: u32 = 0x1116b7b8;
 loop { match pc {
 0x1116b7b8 => {
  { let v = 0x2u32; cpu.push(v); }
  cpu.push(0x1116b7bf); f_11163e5d(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116b7c1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116b7c1); }
 let mut pc: u32 = 0x1116b7c1;
 loop { match pc {
 0x1116b7c1 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x58u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r16(0x0u32.wrapping_add(cpu.eax)) as u32; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x1116b806; continue; }
  pc = 0x1116b7db; continue;
 }
 0x1116b7db => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x1116b802; continue; }
  pc = 0x1116b7de; continue;
 }
 0x1116b7de => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x1116b7fe; continue; }
  pc = 0x1116b7e1; continue;
 }
 0x1116b7e1 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x1116b7fa; continue; }
  pc = 0x1116b7e4; continue;
 }
 0x1116b7e4 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x1116b806; continue; }
  pc = 0x1116b7e7; continue;
 }
 0x1116b7e7 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x1116b7f2; continue; }
  pc = 0x1116b7eb; continue;
 }
 0x1116b7eb => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x1116b85c; continue; }
  pc = 0x1116b7ee; continue;
 }
 0x1116b7ee => {
  { let v = 0x10u32; cpu.push(v); }
  pc = 0x1116b808; continue;
 }
 0x1116b7f2 => {
  { let v: u32 = 0x1u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x1116b85c; continue;
 }
 0x1116b7fa => {
  { let v = 0x12u32; cpu.push(v); }
  pc = 0x1116b808; continue;
 }
 0x1116b7fe => {
  { let v = 0x11u32; cpu.push(v); }
  pc = 0x1116b808; continue;
 }
 0x1116b802 => {
  { let v = 0x4u32; cpu.push(v); }
  pc = 0x1116b808; continue;
 }
 0x1116b806 => {
  { let v = 0x8u32; cpu.push(v); }
  pc = 0x1116b808; continue;
 }
 0x1116b808 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1116b814); f_11164c6e(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1116b85c; continue; }
  pc = 0x1116b81b; continue;
 }
 0x1116b81b => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x10u32); }
  if cpu.zf { pc = 0x1116b833; continue; }
  pc = 0x1116b823; continue;
 }
 0x1116b823 => {
  { cpu.sub32(cpu.eax, 0x16u32); }
  if cpu.zf { pc = 0x1116b833; continue; }
  pc = 0x1116b828; continue;
 }
 0x1116b828 => {
  { cpu.sub32(cpu.eax, 0x1du32); }
  if cpu.zf { pc = 0x1116b833; continue; }
  pc = 0x1116b82d; continue;
 }
 0x1116b82d => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)) & 0xfffffffeu32; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116b845; continue;
 }
 0x1116b833 => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.rf64(0x10u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v: u32 = cpu.ecx & 0xffffffe3u32; cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf64(0xffffffd0u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u32 = cpu.ecx | 0x3u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116b845; continue;
 }
 0x1116b845 => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffa8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116b859); f_111649bb(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x18u32); cpu.esp = v; }
  pc = 0x1116b85c; continue;
 }
 0x1116b85c => {
  { let v = 0xffffu32; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1116b869); f_11164fa2(cpu);
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), 0x8u32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x1116b884; continue; }
  pc = 0x1116b870; continue;
 }
 0x1116b870 => {
  { cpu.sub32(cpu.r32(0x11184520u32), 0x0u32); }
  if !cpu.zf { pc = 0x1116b884; continue; }
  pc = 0x1116b879; continue;
 }
 0x1116b879 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1116b87f); f_1116b891(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x1116b88c; continue; }
  pc = 0x1116b884; continue;
 }
 0x1116b884 => {
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x1116b88b); f_11164f0d(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1116b88c; continue;
 }
 0x1116b88c => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116b891(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116b891); }
 let mut pc: u32 = 0x1116b891;
 loop { match pc {
 0x1116b891 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116b894(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116b894); }
 let mut pc: u32 = 0x1116b894;
 loop { match pc {
 0x1116b894 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { cpu.sub32(cpu.eax, cpu.r32(0x11188680u32)); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.cf { pc = 0x1116b916; continue; }
  pc = 0x1116b8a3; continue;
 }
 0x1116b8a3 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v: u32 = cpu.esi & 0x1fu32; cpu.esi = v; }
  { let v: u32 = 0x11188580u32.wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 3u32); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.esi.wrapping_mul(1))), 0x1u8); }
  if cpu.zf { pc = 0x1116b916; continue; }
  pc = 0x1116b8c0; continue;
 }
 0x1116b8c0 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116b8c6); f_1116bf41(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x1116b8d8; continue; }
  pc = 0x1116b8cc; continue;
 }
 0x1116b8cc => {
  { let v: u32 = 0x9u32; cpu.w32(0x11186d94u32, v); }
  pc = 0x1116b927; continue;
 }
 0x1116b8d8 => {
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175044u32); cpu.push(0x1116b8e9); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0xffffffffu32); }
  if !cpu.zf { pc = 0x1116b8f8; continue; }
  pc = 0x1116b8f0; continue;
 }
 0x1116b8f0 => {
  let t = cpu.r32(0x1117509cu32); cpu.push(0x1116b8f6); cpu.call(t);
  pc = 0x1116b8fa; continue;
 }
 0x1116b8f8 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x1116b8fa; continue;
 }
 0x1116b8fa => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1116b907; continue; }
  pc = 0x1116b8fe; continue;
 }
 0x1116b8fe => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116b904); f_1116a690(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1116b927; continue;
 }
 0x1116b907 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u8 = cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))), 0xfdu8); cpu.w8(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  pc = 0x1116b92a; continue;
 }
 0x1116b916 => {
  { let v: u32 = cpu.r32(0x11186d98u32) & 0x0u32; cpu.w32(0x11186d98u32, v); }
  { let v: u32 = 0x9u32; cpu.w32(0x11186d94u32, v); }
  pc = 0x1116b927; continue;
 }
 0x1116b927 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x1116b92a; continue;
 }
 0x1116b92a => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116b92e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116b92e); }
 let mut pc: u32 = 0x1116b92e;
 loop { match pc {
 0x1116b92e => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x414u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { cpu.sub32(cpu.ecx, cpu.r32(0x11188680u32)); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.cf { pc = 0x1116bac2; continue; }
  pc = 0x1116b949; continue;
 }
 0x1116b949 => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 5u32); cpu.eax = v; }
  { let v: u32 = cpu.esi & 0x1fu32; cpu.esi = v; }
  { let v: u32 = 0x11188580u32.wrapping_add(cpu.eax.wrapping_mul(4)); cpu.ebx = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 3u32); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), 0x1u8); }
  if cpu.zf { pc = 0x1116bac2; continue; }
  pc = 0x1116b96b; continue;
 }
 0x1116b96b => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), cpu.edi); }
  { let v: u32 = cpu.edi; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x1116b97f; continue; }
  pc = 0x1116b978; continue;
 }
 0x1116b978 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1116bad6; continue;
 }
 0x1116b97f => {
  { cpu.and8((cpu.eax as u8), 0x20u8); }
  if cpu.zf { pc = 0x1116b98f; continue; }
  pc = 0x1116b983; continue;
 }
 0x1116b983 => {
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1116b98c); f_1116b894(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1116b98f; continue;
 }
 0x1116b98f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.eax)), 0x80u8); }
  if cpu.zf { pc = 0x1116ba5e; continue; }
  pc = 0x1116b99d; continue;
 }
 0x1116b99d => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), cpu.edi); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  if (cpu.cf || cpu.zf) { pc = 0x1116ba96; continue; }
  pc = 0x1116b9af; continue;
 }
 0x1116b9af => {
  { let v: u32 = 0xfffffbecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  pc = 0x1116b9b5; continue;
 }
 0x1116b9b5 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x10u32.wrapping_add(cpu.ebp))); }
  if !cpu.cf { pc = 0x1116b9e9; continue; }
  pc = 0x1116b9c0; continue;
 }
 0x1116b9c0 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), 0xau8); }
  if !cpu.zf { pc = 0x1116b9d4; continue; }
  pc = 0x1116b9cd; continue;
 }
 0x1116b9cd => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0xdu8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x1116b9d4; continue;
 }
 0x1116b9d4 => {
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = 0xfffffbecu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.edx); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x400u32); }
  if (cpu.sf != cpu.of) { pc = 0x1116b9b5; continue; }
  pc = 0x1116b9e9; continue;
 }
 0x1116b9e9 => {
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = 0xfffffbecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffbecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.push(v); }
  let t = cpu.r32(0x11175050u32); cpu.push(0x1116ba0c); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1116ba53; continue; }
  pc = 0x1116ba10; continue;
 }
 0x1116ba10 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)).wrapping_add(cpu.eax); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if (cpu.sf != cpu.of) { pc = 0x1116ba25; continue; }
  pc = 0x1116ba1a; continue;
 }
 0x1116ba1a => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x10u32.wrapping_add(cpu.ebp))); }
  if cpu.cf { pc = 0x1116b9af; continue; }
  pc = 0x1116ba25; continue;
 }
 0x1116ba25 => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x1116ba27; continue;
 }
 0x1116ba27 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if !cpu.zf { pc = 0x1116babd; continue; }
  pc = 0x1116ba32; continue;
 }
 0x1116ba32 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), cpu.edi); }
  if cpu.zf { pc = 0x1116ba96; continue; }
  pc = 0x1116ba37; continue;
 }
 0x1116ba37 => {
  { let v = 0x5u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), cpu.eax); }
  if !cpu.zf { pc = 0x1116ba8b; continue; }
  pc = 0x1116ba3f; continue;
 }
 0x1116ba3f => {
  { let v: u32 = 0x9u32; cpu.w32(0x11186d94u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x11186d98u32, v); }
  pc = 0x1116bad3; continue;
 }
 0x1116ba53 => {
  let t = cpu.r32(0x1117509cu32); cpu.push(0x1116ba59); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116ba25; continue;
 }
 0x1116ba5e => {
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(v); }
  let t = cpu.r32(0x11175050u32); cpu.push(0x1116ba71); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1116ba80; continue; }
  pc = 0x1116ba75; continue;
 }
 0x1116ba75 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116ba27; continue;
 }
 0x1116ba80 => {
  let t = cpu.r32(0x1117509cu32); cpu.push(0x1116ba86); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116ba27; continue;
 }
 0x1116ba8b => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1116ba93); f_1116a690(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1116bad3; continue;
 }
 0x1116ba96 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))), 0x40u8); }
  if cpu.zf { pc = 0x1116baab; continue; }
  pc = 0x1116ba9f; continue;
 }
 0x1116ba9f => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x1au8); }
  if cpu.zf { pc = 0x1116b978; continue; }
  pc = 0x1116baab; continue;
 }
 0x1116baab => {
  { let v: u32 = 0x1cu32; cpu.w32(0x11186d94u32, v); }
  { let v: u32 = cpu.edi; cpu.w32(0x11186d98u32, v); }
  pc = 0x1116bad3; continue;
 }
 0x1116babd => {
  { let v: u32 = cpu.sub32(cpu.eax, cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  pc = 0x1116bad6; continue;
 }
 0x1116bac2 => {
  { let v: u32 = cpu.r32(0x11186d98u32) & 0x0u32; cpu.w32(0x11186d98u32, v); }
  { let v: u32 = 0x9u32; cpu.w32(0x11186d94u32, v); }
  pc = 0x1116bad3; continue;
 }
 0x1116bad3 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x1116bad6; continue;
 }
 0x1116bad6 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116badb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116badb); }
 let mut pc: u32 = 0x1116badb;
 loop { match pc {
 0x1116badb => {
  { let v: u32 = cpu.inc32(cpu.r32(0x11187058u32)); cpu.w32(0x11187058u32, v); }
  { let v = 0x1000u32; cpu.push(v); }
  cpu.push(0x1116baeb); f_111631dd(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  if cpu.zf { pc = 0x1116bb04; continue; }
  pc = 0x1116baf7; continue;
 }
 0x1116baf7 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)) | 0x8u32; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x1000u32; cpu.w32(0x18u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1116bb15; continue;
 }
 0x1116bb04 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)) | 0x4u32; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x2u32; cpu.w32(0x18u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1116bb15; continue;
 }
 0x1116bb15 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.r32(0x4u32.wrapping_add(cpu.ecx)), 0x0u32); cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116bb1f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116bb1f); }
 let mut pc: u32 = 0x1116bb1f;
 loop { match pc {
 0x1116bb1f => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x11188680u32)); }
  if cpu.cf { pc = 0x1116bb2e; continue; }
  pc = 0x1116bb2b; continue;
 }
 0x1116bb2b => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116bb2e => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11188580u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(8))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.and32(cpu.eax, 0x40u32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116bb45(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116bb45); }
 let mut pc: u32 = 0x1116bb45;
 loop { match pc {
 0x1116bb45 => {
  { let v: u32 = cpu.r32(0x11188560u32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x14u32; cpu.push(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  if !cpu.zf { pc = 0x1116bb59; continue; }
  pc = 0x1116bb52; continue;
 }
 0x1116bb52 => {
  { let v: u32 = 0x200u32; cpu.eax = v; }
  pc = 0x1116bb5f; continue;
 }
 0x1116bb59 => {
  { cpu.sub32(cpu.eax, cpu.esi); }
  if (cpu.sf == cpu.of) { pc = 0x1116bb64; continue; }
  pc = 0x1116bb5d; continue;
 }
 0x1116bb5d => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x1116bb5f; continue;
 }
 0x1116bb5f => {
  { let v: u32 = cpu.eax; cpu.w32(0x11188560u32, v); }
  pc = 0x1116bb64; continue;
 }
 0x1116bb64 => {
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116bb6c); f_1116d797(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x11187548u32, v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x1116bb98; continue; }
  pc = 0x1116bb77; continue;
 }
 0x1116bb77 => {
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0x11188560u32, v); }
  cpu.push(0x1116bb85); f_1116d797(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x11187548u32, v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x1116bb98; continue; }
  pc = 0x1116bb90; continue;
 }
 0x1116bb90 => {
  { let v = 0x1au32; cpu.push(v); }
  cpu.push(0x1116bb97); f_11163e5d(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1116bb98; continue;
 }
 0x1116bb98 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = 0x11184528u32; cpu.eax = v; }
  pc = 0x1116bb9f; continue;
 }
 0x1116bb9f => {
  { let v: u32 = cpu.r32(0x11187548u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(1)), v); }
  { let v: u32 = cpu.eax.wrapping_add(0x20u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, 0x111847a8u32); }
  if (cpu.sf != cpu.of) { pc = 0x1116bb9f; continue; }
  pc = 0x1116bbb5; continue;
 }
 0x1116bbb5 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = 0x11184538u32; cpu.ecx = v; }
  pc = 0x1116bbbc; continue;
 }
 0x1116bbbc => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 5u32); cpu.eax = v; }
  { let v: u32 = cpu.esi & 0x1fu32; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x11188580u32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(8))); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x1116bbd9; continue; }
  pc = 0x1116bbd5; continue;
 }
 0x1116bbd5 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1116bbdc; continue; }
  pc = 0x1116bbd9; continue;
 }
 0x1116bbd9 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | 0xffffffffu32; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1116bbdc; continue;
 }
 0x1116bbdc => {
  { let v: u32 = cpu.ecx.wrapping_add(0x20u32); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { cpu.sub32(cpu.ecx, 0x11184598u32); }
  if (cpu.sf != cpu.of) { pc = 0x1116bbbc; continue; }
  pc = 0x1116bbe8; continue;
 }
 0x1116bbe8 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116bbea(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116bbea); }
 let mut pc: u32 = 0x1116bbea;
 loop { match pc {
 0x1116bbea => {
  cpu.push(0x1116bbef); f_1116638d(cpu);
  { cpu.sub8(cpu.r8(0x11186dd4u32), 0x0u8); }
  if cpu.zf { pc = 0x1116bbfd; continue; }
  pc = 0x1116bbf8; continue;
 }
 0x1116bbf8 => {
  pc = 0x1116d814; continue;
 }
 0x1116bbfd => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116d814 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x3u32; cpu.push(v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x11188560u32), cpu.esi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1116d867; continue; }
  pc = 0x1116d823; continue;
 }
 0x1116d823 => {
  { let v: u32 = cpu.r32(0x11187548u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1116d85e; continue; }
  pc = 0x1116d82f; continue;
 }
 0x1116d82f => {
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.eax)), 0x83u8); }
  if cpu.zf { pc = 0x1116d842; continue; }
  pc = 0x1116d835; continue;
 }
 0x1116d835 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116d83b); f_11161792(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x1116d842; continue; }
  pc = 0x1116d841; continue;
 }
 0x1116d841 => {
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x1116d842; continue;
 }
 0x1116d842 => {
  { cpu.sub32(cpu.esi, 0x14u32); }
  if (cpu.sf != cpu.of) { pc = 0x1116d85e; continue; }
  pc = 0x1116d847; continue;
 }
 0x1116d847 => {
  { let v: u32 = cpu.r32(0x11187548u32); cpu.eax = v; }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.push(v); }
  cpu.push(0x1116d854); f_11163251(cpu);
  { let v: u32 = cpu.r32(0x11187548u32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))) & 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4)), v); }
  pc = 0x1116d85e; continue;
 }
 0x1116d85e => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.r32(0x11188560u32)); }
  if (cpu.sf != cpu.of) { pc = 0x1116d823; continue; }
  pc = 0x1116d867; continue;
 }
 0x1116d867 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116bbfe(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116bbfe); }
 let mut pc: u32 = 0x1116bbfe;
 loop { match pc {
 0x1116bbfe => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1116bc0a; continue; }
  pc = 0x1116bc08; continue;
 }
 0x1116bc08 => {
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116bc0a => {
  { cpu.sub32(cpu.r32(0x11186de8u32), 0x0u32); }
  if !cpu.zf { pc = 0x1116bc25; continue; }
  pc = 0x1116bc13; continue;
 }
 0x1116bc13 => {
  { let v: u16 = cpu.r16(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), 0xffu16); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1116bc57; continue; }
  pc = 0x1116bc1e; continue;
 }
 0x1116bc1e => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116bc25 => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x11184034u32); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x220u32; cpu.push(v); }
  { let v = cpu.r32(0x11186df8u32); cpu.push(v); }
  let t = cpu.r32(0x111750d0u32); cpu.push(0x1116bc4d); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1116bc57; continue; }
  pc = 0x1116bc51; continue;
 }
 0x1116bc51 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x1116bc64; continue; }
  pc = 0x1116bc57; continue;
 }
 0x1116bc57 => {
  { let v: u32 = 0x2au32; cpu.w32(0x11186d94u32, v); }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x1116bc64; continue;
 }
 0x1116bc64 => {
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116bc66(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116bc66); }
 let mut pc: u32 = 0x1116bc66;
 loop { match pc {
 0x1116616c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11178108u32; cpu.push(v); }
  { let v = 0x11169044u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x11186d88u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x111661b4; continue; }
  pc = 0x1116619e; continue;
 }
 0x1116619e => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  let t = cpu.eax; cpu.push(0x111661a7); cpu.call(t);
  pc = 0x111661b0; continue;
 }
 0x111661b0 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x111661b4; continue;
 }
 0x111661b4 => {
  { let v: u32 = cpu.or32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0xffffffffu32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x111661bd); f_111661bd(cpu);
  f_111661bd(cpu); return;
 }
 0x1116bc66 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0xe06d7363u32); }
  if !cpu.zf { pc = 0x1116bc89; continue; }
  pc = 0x1116bc75; continue;
 }
 0x1116bc75 => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.eax)), 0x3u32); }
  if !cpu.zf { pc = 0x1116bc89; continue; }
  pc = 0x1116bc7b; continue;
 }
 0x1116bc7b => {
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.eax)), 0x19930520u32); }
  if !cpu.zf { pc = 0x1116bc89; continue; }
  pc = 0x1116bc84; continue;
 }
 0x1116bc84 => {
  pc = 0x1116616c; continue;
 }
 0x1116bc89 => {
  { let v: u32 = cpu.r32(0x1118705cu32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1116bca6; continue; }
  pc = 0x1116bc92; continue;
 }
 0x1116bc92 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116bc98); f_1116bd02(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x1116bca6; continue; }
  pc = 0x1116bc9d; continue;
 }
 0x1116bc9d => {
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x1118705cu32); cpu.push(0x1116bca4); cpu.call(t);
  pc = 0x1116bca8; continue;
 }
 0x1116bca6 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1116bca8; continue;
 }
 0x1116bca8 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116bcac(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116bcac); }
 let mut pc: u32 = 0x1116bcac;
 loop { match pc {
 0x1116bcac => {
  { let v = 0x1116bc66u32; cpu.push(v); }
  let t = cpu.r32(0x11175120u32); cpu.push(0x1116bcb7); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x1118705cu32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116bcbd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116bcbd); }
 let mut pc: u32 = 0x1116bcbd;
 loop { match pc {
 0x1116bcbd => {
  { let v = cpu.r32(0x1118705cu32); cpu.push(v); }
  let t = cpu.r32(0x11175120u32); cpu.push(0x1116bcc9); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116bcca(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116bcca); }
 let mut pc: u32 = 0x1116bcca;
 loop { match pc {
 0x1116bcca => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  let t = cpu.r32(0x11175124u32); cpu.push(0x1116bcdc); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1116bce2; continue; }
  pc = 0x1116bce0; continue;
 }
 0x1116bce0 => {
  { let v: u32 = cpu.xor32(cpu.esi, cpu.esi); cpu.esi = v; }
  pc = 0x1116bce2; continue;
 }
 0x1116bce2 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116bce6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116bce6); }
 let mut pc: u32 = 0x1116bce6;
 loop { match pc {
 0x1116bce6 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  let t = cpu.r32(0x111750f0u32); cpu.push(0x1116bcf8); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1116bcfe; continue; }
  pc = 0x1116bcfc; continue;
 }
 0x1116bcfc => {
  { let v: u32 = cpu.xor32(cpu.esi, cpu.esi); cpu.esi = v; }
  pc = 0x1116bcfe; continue;
 }
 0x1116bcfe => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116bd02(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116bd02); }
 let mut pc: u32 = 0x1116bd02;
 loop { match pc {
 0x1116bd02 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.push(v); }
  let t = cpu.r32(0x11175128u32); cpu.push(0x1116bd10); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1116bd16; continue; }
  pc = 0x1116bd14; continue;
 }
 0x1116bd14 => {
  { let v: u32 = cpu.xor32(cpu.esi, cpu.esi); cpu.esi = v; }
  pc = 0x1116bd16; continue;
 }
 0x1116bd16 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116bd20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116bd20); }
 let mut pc: u32 = 0x1116bd20;
 loop { match pc {
 0x1116bd20 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.edx, 0x3u32); }
  if !cpu.zf { pc = 0x1116bd6c; continue; }
  pc = 0x1116bd30; continue;
 }
 0x1116bd30 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { cpu.sub8((cpu.eax as u8), cpu.r8(0x0u32.wrapping_add(cpu.ecx))); }
  if !cpu.zf { pc = 0x1116bd64; continue; }
  pc = 0x1116bd36; continue;
 }
 0x1116bd36 => {
  { let v: u8 = cpu.or8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x1116bd60; continue; }
  pc = 0x1116bd3a; continue;
 }
 0x1116bd3a => {
  { cpu.sub8(((cpu.eax >> 8) as u8), cpu.r8(0x1u32.wrapping_add(cpu.ecx))); }
  if !cpu.zf { pc = 0x1116bd64; continue; }
  pc = 0x1116bd3f; continue;
 }
 0x1116bd3f => {
  { let v: u8 = cpu.or8(((cpu.eax >> 8) as u8), ((cpu.eax >> 8) as u8)); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  if cpu.zf { pc = 0x1116bd60; continue; }
  pc = 0x1116bd43; continue;
 }
 0x1116bd43 => {
  { let v: u32 = cpu.shr32(cpu.eax, 16u32); cpu.eax = v; }
  { cpu.sub8((cpu.eax as u8), cpu.r8(0x2u32.wrapping_add(cpu.ecx))); }
  if !cpu.zf { pc = 0x1116bd64; continue; }
  pc = 0x1116bd4b; continue;
 }
 0x1116bd4b => {
  { let v: u8 = cpu.or8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x1116bd60; continue; }
  pc = 0x1116bd4f; continue;
 }
 0x1116bd4f => {
  { cpu.sub8(((cpu.eax >> 8) as u8), cpu.r8(0x3u32.wrapping_add(cpu.ecx))); }
  if !cpu.zf { pc = 0x1116bd64; continue; }
  pc = 0x1116bd54; continue;
 }
 0x1116bd54 => {
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x4u32); cpu.edx = v; }
  { let v: u8 = cpu.or8(((cpu.eax >> 8) as u8), ((cpu.eax >> 8) as u8)); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  if !cpu.zf { pc = 0x1116bd30; continue; }
  pc = 0x1116bd5e; continue;
 }
 0x1116bd5e => {
  { let v: u32 = cpu.edi; cpu.edi = v; }
  pc = 0x1116bd60; continue;
 }
 0x1116bd60 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116bd64 => {
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116bd6c => {
  { cpu.and32(cpu.edx, 0x1u32); }
  if cpu.zf { pc = 0x1116bd88; continue; }
  pc = 0x1116bd74; continue;
 }
 0x1116bd74 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { cpu.sub8((cpu.eax as u8), cpu.r8(0x0u32.wrapping_add(cpu.ecx))); }
  if !cpu.zf { pc = 0x1116bd64; continue; }
  pc = 0x1116bd7b; continue;
 }
 0x1116bd7b => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u8 = cpu.or8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x1116bd60; continue; }
  pc = 0x1116bd80; continue;
 }
 0x1116bd80 => {
  { cpu.and32(cpu.edx, 0x2u32); }
  if cpu.zf { pc = 0x1116bd30; continue; }
  pc = 0x1116bd88; continue;
 }
 0x1116bd88 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.edx)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.edx.wrapping_add(0x2u32); cpu.edx = v; }
  { cpu.sub8((cpu.eax as u8), cpu.r8(0x0u32.wrapping_add(cpu.ecx))); }
  if !cpu.zf { pc = 0x1116bd64; continue; }
  pc = 0x1116bd92; continue;
 }
 0x1116bd92 => {
  { let v: u8 = cpu.or8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x1116bd60; continue; }
  pc = 0x1116bd96; continue;
 }
 0x1116bd96 => {
  { cpu.sub8(((cpu.eax >> 8) as u8), cpu.r8(0x1u32.wrapping_add(cpu.ecx))); }
  if !cpu.zf { pc = 0x1116bd64; continue; }
  pc = 0x1116bd9b; continue;
 }
 0x1116bd9b => {
  { let v: u8 = cpu.or8(((cpu.eax >> 8) as u8), ((cpu.eax >> 8) as u8)); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  if cpu.zf { pc = 0x1116bd60; continue; }
  pc = 0x1116bd9f; continue;
 }
 0x1116bd9f => {
  { let v: u32 = cpu.ecx.wrapping_add(0x2u32); cpu.ecx = v; }
  pc = 0x1116bd30; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116bdbb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116bdbb); }
 let mut pc: u32 = 0x1116bdbb;
 loop { match pc {
 0x1116bdbb => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx | 0xffffffffu32; cpu.ebx = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = 0x11188580u32; cpu.ecx = v; }
  pc = 0x1116bdca; continue;
 }
 0x1116bdca => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1116be07; continue; }
  pc = 0x1116bdd0; continue;
 }
 0x1116bdd0 => {
  { let v: u32 = 0x100u32.wrapping_add(cpu.eax); cpu.edx = v; }
  pc = 0x1116bdd6; continue;
 }
 0x1116bdd6 => {
  { cpu.sub32(cpu.eax, cpu.edx); }
  if !cpu.cf { pc = 0x1116bdf6; continue; }
  pc = 0x1116bdda; continue;
 }
 0x1116bdda => {
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.eax)), 0x1u8); }
  if cpu.zf { pc = 0x1116bde5; continue; }
  pc = 0x1116bde0; continue;
 }
 0x1116bde0 => {
  { let v: u32 = cpu.eax.wrapping_add(0x8u32); cpu.eax = v; }
  pc = 0x1116bdd6; continue;
 }
 0x1116bde5 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)) | 0xffffffffu32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 3u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0xffffffffu32); }
  if !cpu.zf { pc = 0x1116be4a; continue; }
  pc = 0x1116bdf6; continue;
 }
 0x1116bdf6 => {
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x20u32); cpu.esi = v; }
  { cpu.sub32(cpu.ecx, 0x11188680u32); }
  if (cpu.sf != cpu.of) { pc = 0x1116bdca; continue; }
  pc = 0x1116be05; continue;
 }
 0x1116be05 => {
  pc = 0x1116be4a; continue;
 }
 0x1116be07 => {
  { let v: u32 = 0x100u32; cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1116be12); f_111631dd(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x1116be4a; continue; }
  pc = 0x1116be17; continue;
 }
 0x1116be17 => {
  { let v: u32 = cpu.r32(0x11188680u32).wrapping_add(0x20u32); cpu.w32(0x11188680u32, v); }
  { let v: u32 = 0x11188580u32.wrapping_add(cpu.edi.wrapping_mul(4)); cpu.ecx = v; }
  { let v: u32 = 0x100u32.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1116be2d; continue;
 }
 0x1116be2d => {
  { cpu.sub32(cpu.eax, cpu.edx); }
  if !cpu.cf { pc = 0x1116be45; continue; }
  pc = 0x1116be31; continue;
 }
 0x1116be31 => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.eax)) & 0x0u8; cpu.w8(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)) | 0xffffffffu32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = 0xau8; cpu.w8(0x5u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x8u32); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.esi); cpu.edx = v; }
  pc = 0x1116be2d; continue;
 }
 0x1116be45 => {
  { let v: u32 = cpu.shl32(cpu.edi, 5u32); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.ebx = v; }
  pc = 0x1116be4a; continue;
 }
 0x1116be4a => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116be50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116be50); }
 let mut pc: u32 = 0x1116be50;
 loop { match pc {
 0x1116be50 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.sub32(cpu.eax, cpu.r32(0x11188680u32)); }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.cf { pc = 0x1116beb0; continue; }
  pc = 0x1116be5e; continue;
 }
 0x1116be5e => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v: u32 = cpu.esi & 0x1fu32; cpu.esi = v; }
  { let v: u32 = 0x11188580u32.wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 3u32); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.esi.wrapping_mul(1))), 0xffffffffu32); }
  if !cpu.zf { pc = 0x1116beb0; continue; }
  pc = 0x1116be7a; continue;
 }
 0x1116be7a => {
  { cpu.sub32(cpu.r32(0x11186d68u32), 0x1u32); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  if !cpu.zf { pc = 0x1116bea6; continue; }
  pc = 0x1116be88; continue;
 }
 0x1116be88 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x0u32); cpu.eax = v; }
  if cpu.zf { pc = 0x1116be9d; continue; }
  pc = 0x1116be8d; continue;
 }
 0x1116be8d => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x1116be98; continue; }
  pc = 0x1116be90; continue;
 }
 0x1116be90 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x1116bea6; continue; }
  pc = 0x1116be93; continue;
 }
 0x1116be93 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0xfffffff4u32; cpu.push(v); }
  pc = 0x1116bea0; continue;
 }
 0x1116be98 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0xfffffff5u32; cpu.push(v); }
  pc = 0x1116bea0; continue;
 }
 0x1116be9d => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0xfffffff6u32; cpu.push(v); }
  pc = 0x1116bea0; continue;
 }
 0x1116bea0 => {
  let t = cpu.r32(0x1117512cu32); cpu.push(0x1116bea6); cpu.call(t);
  pc = 0x1116bea6; continue;
 }
 0x1116bea6 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x1116bec4; continue;
 }
 0x1116beb0 => {
  { let v: u32 = cpu.r32(0x11186d98u32) & 0x0u32; cpu.w32(0x11186d98u32, v); }
  { let v: u32 = 0x9u32; cpu.w32(0x11186d94u32, v); }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x1116bec4; continue;
 }
 0x1116bec4 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116bec7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116bec7); }
 let mut pc: u32 = 0x1116bec7;
 loop { match pc {
 0x1116bec7 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.sub32(cpu.ecx, cpu.r32(0x11188680u32)); }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.cf { pc = 0x1116bf2a; continue; }
  pc = 0x1116bed5; continue;
 }
 0x1116bed5 => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 5u32); cpu.eax = v; }
  { let v: u32 = cpu.esi & 0x1fu32; cpu.esi = v; }
  { let v: u32 = 0x11188580u32.wrapping_add(cpu.eax.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 3u32); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.eax)), 0x1u8); }
  if cpu.zf { pc = 0x1116bf2a; continue; }
  pc = 0x1116bef3; continue;
 }
 0x1116bef3 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0xffffffffu32); }
  if cpu.zf { pc = 0x1116bf2a; continue; }
  pc = 0x1116bef8; continue;
 }
 0x1116bef8 => {
  { cpu.sub32(cpu.r32(0x11186d68u32), 0x1u32); }
  if !cpu.zf { pc = 0x1116bf20; continue; }
  pc = 0x1116bf01; continue;
 }
 0x1116bf01 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.ecx, cpu.eax); cpu.ecx = v; }
  if cpu.zf { pc = 0x1116bf17; continue; }
  pc = 0x1116bf07; continue;
 }
 0x1116bf07 => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if cpu.zf { pc = 0x1116bf12; continue; }
  pc = 0x1116bf0a; continue;
 }
 0x1116bf0a => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { pc = 0x1116bf20; continue; }
  pc = 0x1116bf0d; continue;
 }
 0x1116bf0d => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0xfffffff4u32; cpu.push(v); }
  pc = 0x1116bf1a; continue;
 }
 0x1116bf12 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0xfffffff5u32; cpu.push(v); }
  pc = 0x1116bf1a; continue;
 }
 0x1116bf17 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0xfffffff6u32; cpu.push(v); }
  pc = 0x1116bf1a; continue;
 }
 0x1116bf1a => {
  let t = cpu.r32(0x1117512cu32); cpu.push(0x1116bf20); cpu.call(t);
  pc = 0x1116bf20; continue;
 }
 0x1116bf20 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))) | 0xffffffffu32; cpu.w32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1116bf3e; continue;
 }
 0x1116bf2a => {
  { let v: u32 = cpu.r32(0x11186d98u32) & 0x0u32; cpu.w32(0x11186d98u32, v); }
  { let v: u32 = 0x9u32; cpu.w32(0x11186d94u32, v); }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x1116bf3e; continue;
 }
 0x1116bf3e => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116bf41(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116bf41); }
 let mut pc: u32 = 0x1116bf41;
 loop { match pc {
 0x1116bf41 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x11188680u32)); }
  if !cpu.cf { pc = 0x1116bf69; continue; }
  pc = 0x1116bf4d; continue;
 }
 0x1116bf4d => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11188580u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.ecx = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(8))), 0x1u8); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.eax = v; }
  if cpu.zf { pc = 0x1116bf69; continue; }
  pc = 0x1116bf66; continue;
 }
 0x1116bf66 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116bf69 => {
  { let v: u32 = cpu.r32(0x11186d98u32) & 0x0u32; cpu.w32(0x11186d98u32, v); }
  { let v: u32 = 0x9u32; cpu.w32(0x11186d94u32, v); }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116bf7e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116bf7e); }
 let mut pc: u32 = 0x1116bf7e;
 loop { match pc {
 0x1116bf7e => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x11188680u32)); }
  if !cpu.cf { pc = 0x1116bfc7; continue; }
  pc = 0x1116bf8a; continue;
 }
 0x1116bf8a => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx & 0x1fu32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x11188580u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.ecx = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(8))), 0x1u8); }
  if cpu.zf { pc = 0x1116bfc7; continue; }
  pc = 0x1116bfa2; continue;
 }
 0x1116bfa2 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116bfa8); f_1116bf41(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175130u32); cpu.push(0x1116bfb0); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1116bfbc; continue; }
  pc = 0x1116bfb4; continue;
 }
 0x1116bfb4 => {
  let t = cpu.r32(0x1117509cu32); cpu.push(0x1116bfba); cpu.call(t);
  pc = 0x1116bfbe; continue;
 }
 0x1116bfbc => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x1116bfbe; continue;
 }
 0x1116bfbe => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1116bfd4; continue; }
  pc = 0x1116bfc2; continue;
 }
 0x1116bfc2 => {
  { let v: u32 = cpu.eax; cpu.w32(0x11186d98u32, v); }
  pc = 0x1116bfc7; continue;
 }
 0x1116bfc7 => {
  { let v: u32 = 0x9u32; cpu.w32(0x11186d94u32, v); }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x1116bfd4; continue;
 }
 0x1116bfd4 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116bfd5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116bfd5); }
 let mut pc: u32 = 0x1116bfd5;
 loop { match pc {
 0x1116bfd5 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x1cu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.and8((cpu.ecx as u8), 0x80u8); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0xcu32; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x1116bffb; continue; }
  pc = 0x1116bff2; continue;
 }
 0x1116bff2 => {
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0x10u8; cpu.w8(0xffffffffu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116c006; continue;
 }
 0x1116bffb => {
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0xffffffffu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x1u32; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116c006; continue;
 }
 0x1116c006 => {
  { let v: u32 = 0x8000u32; cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.ecx); }
  if !cpu.zf { pc = 0x1116c020; continue; }
  pc = 0x1116c00f; continue;
 }
 0x1116c00f => {
  { cpu.and8(((cpu.ecx >> 8) as u8), 0x40u8); }
  if !cpu.zf { pc = 0x1116c01c; continue; }
  pc = 0x1116c014; continue;
 }
 0x1116c014 => {
  { cpu.sub32(cpu.r32(0x11187090u32), cpu.eax); }
  if cpu.zf { pc = 0x1116c020; continue; }
  pc = 0x1116c01c; continue;
 }
 0x1116c01c => {
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)) | 0x80u8; cpu.w8(0xffffffffu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116c020; continue;
 }
 0x1116c020 => {
  { let v = 0x3u32; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.eax & cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.ebx); cpu.eax = v; }
  if cpu.zf { pc = 0x1116c058; continue; }
  pc = 0x1116c02b; continue;
 }
 0x1116c02b => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x1116c04f; continue; }
  pc = 0x1116c02e; continue;
 }
 0x1116c02e => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x1116c046; continue; }
  pc = 0x1116c031; continue;
 }
 0x1116c031 => {
  { let v: u32 = 0x16u32; cpu.w32(0x11186d94u32, v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x11186d98u32, v); }
  pc = 0x1116c26b; continue;
 }
 0x1116c046 => {
  { let v: u32 = 0xc0000000u32; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116c05f; continue;
 }
 0x1116c04f => {
  { let v: u32 = 0x40000000u32; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116c05f; continue;
 }
 0x1116c058 => {
  { let v: u32 = 0x80000000u32; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116c05f; continue;
 }
 0x1116c05f => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x10u32); }
  if cpu.zf { pc = 0x1116c08d; continue; }
  pc = 0x1116c067; continue;
 }
 0x1116c067 => {
  { cpu.sub32(cpu.eax, 0x20u32); }
  if cpu.zf { pc = 0x1116c084; continue; }
  pc = 0x1116c06c; continue;
 }
 0x1116c06c => {
  { cpu.sub32(cpu.eax, 0x30u32); }
  if cpu.zf { pc = 0x1116c07b; continue; }
  pc = 0x1116c071; continue;
 }
 0x1116c071 => {
  { cpu.sub32(cpu.eax, 0x40u32); }
  if !cpu.zf { pc = 0x1116c031; continue; }
  pc = 0x1116c076; continue;
 }
 0x1116c076 => {
  { let v: u32 = cpu.esi; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116c090; continue;
 }
 0x1116c07b => {
  { let v: u32 = 0x2u32; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116c090; continue;
 }
 0x1116c084 => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116c090; continue;
 }
 0x1116c08d => {
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116c090; continue;
 }
 0x1116c090 => {
  { let v: u32 = 0x700u32; cpu.edx = v; }
  { let v: u32 = 0x400u32; cpu.eax = v; }
  { let v: u32 = cpu.ecx & cpu.edx; cpu.ecx = v; }
  { let v: u32 = 0x100u32; cpu.edi = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1116c0da; continue; }
  pc = 0x1116c0a5; continue;
 }
 0x1116c0a5 => {
  if cpu.zf { pc = 0x1116c0d5; continue; }
  pc = 0x1116c0a7; continue;
 }
 0x1116c0a7 => {
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x1116c0d5; continue; }
  pc = 0x1116c0ab; continue;
 }
 0x1116c0ab => {
  { cpu.sub32(cpu.ecx, cpu.edi); }
  if cpu.zf { pc = 0x1116c0cc; continue; }
  pc = 0x1116c0af; continue;
 }
 0x1116c0af => {
  { cpu.sub32(cpu.ecx, 0x200u32); }
  if cpu.zf { pc = 0x1116c0f3; continue; }
  pc = 0x1116c0b7; continue;
 }
 0x1116c0b7 => {
  { cpu.sub32(cpu.ecx, 0x300u32); }
  if !cpu.zf { pc = 0x1116c031; continue; }
  pc = 0x1116c0c3; continue;
 }
 0x1116c0c3 => {
  { let v: u32 = 0x2u32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116c103; continue;
 }
 0x1116c0cc => {
  { let v: u32 = 0x4u32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116c103; continue;
 }
 0x1116c0d5 => {
  { let v: u32 = cpu.esi; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116c103; continue;
 }
 0x1116c0da => {
  { cpu.sub32(cpu.ecx, 0x500u32); }
  if cpu.zf { pc = 0x1116c0fc; continue; }
  pc = 0x1116c0e2; continue;
 }
 0x1116c0e2 => {
  { cpu.sub32(cpu.ecx, 0x600u32); }
  if cpu.zf { pc = 0x1116c0f3; continue; }
  pc = 0x1116c0ea; continue;
 }
 0x1116c0ea => {
  { cpu.sub32(cpu.ecx, cpu.edx); }
  if cpu.zf { pc = 0x1116c0fc; continue; }
  pc = 0x1116c0ee; continue;
 }
 0x1116c0ee => {
  pc = 0x1116c031; continue;
 }
 0x1116c0f3 => {
  { let v: u32 = 0x5u32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116c103; continue;
 }
 0x1116c0fc => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116c103; continue;
 }
 0x1116c103 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x80u32; cpu.esi = v; }
  { cpu.and32(cpu.edi, cpu.eax); }
  if cpu.zf { pc = 0x1116c122; continue; }
  pc = 0x1116c10f; continue;
 }
 0x1116c10f => {
  { let v: u32 = cpu.r32(0x11186d9cu32); cpu.ecx = v; }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.and8((cpu.ecx as u8), 0x80u8); }
  if !cpu.zf { pc = 0x1116c122; continue; }
  pc = 0x1116c11f; continue;
 }
 0x1116c11f => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x1116c122; continue;
 }
 0x1116c122 => {
  { cpu.and8((cpu.eax as u8), 0x40u8); }
  if cpu.zf { pc = 0x1116c130; continue; }
  pc = 0x1116c126; continue;
 }
 0x1116c126 => {
  { let v: u32 = cpu.esi | 0x4000000u32; cpu.esi = v; }
  { let v: u8 = cpu.r8(0xfffffff6u32.wrapping_add(cpu.ebp)) | 0x1u8; cpu.w8(0xfffffff6u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116c130; continue;
 }
 0x1116c130 => {
  { cpu.and8(((cpu.eax >> 8) as u8), 0x10u8); }
  if cpu.zf { pc = 0x1116c137; continue; }
  pc = 0x1116c135; continue;
 }
 0x1116c135 => {
  { let v: u32 = cpu.esi | cpu.edi; cpu.esi = v; }
  pc = 0x1116c137; continue;
 }
 0x1116c137 => {
  { cpu.and8((cpu.eax as u8), 0x20u8); }
  if cpu.zf { pc = 0x1116c143; continue; }
  pc = 0x1116c13b; continue;
 }
 0x1116c13b => {
  { let v: u32 = cpu.esi | 0x8000000u32; cpu.esi = v; }
  pc = 0x1116c14d; continue;
 }
 0x1116c143 => {
  { cpu.and8((cpu.eax as u8), 0x10u8); }
  if cpu.zf { pc = 0x1116c14d; continue; }
  pc = 0x1116c147; continue;
 }
 0x1116c147 => {
  { let v: u32 = cpu.esi | 0x10000000u32; cpu.esi = v; }
  pc = 0x1116c14d; continue;
 }
 0x1116c14d => {
  cpu.push(0x1116c152); f_1116bdbb(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.edi | 0xffffffffu32; cpu.edi = v; }
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if !cpu.zf { pc = 0x1116c16e; continue; }
  pc = 0x1116c15b; continue;
 }
 0x1116c15b => {
  { let v: u32 = cpu.and32(cpu.r32(0x11186d98u32), 0x0u32); cpu.w32(0x11186d98u32, v); }
  { let v: u32 = 0x18u32; cpu.w32(0x11186d94u32, v); }
  pc = 0x1116c1ac; continue;
 }
 0x1116c16e => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x1117504cu32); cpu.push(0x1116c187); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.edi); }
  if cpu.zf { pc = 0x1116c19f; continue; }
  pc = 0x1116c18d; continue;
 }
 0x1116c18d => {
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x11175104u32); cpu.push(0x1116c194); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1116c1b3; continue; }
  pc = 0x1116c198; continue;
 }
 0x1116c198 => {
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x11175040u32); cpu.push(0x1116c19f); cpu.call(t);
  pc = 0x1116c19f; continue;
 }
 0x1116c19f => {
  let t = cpu.r32(0x1117509cu32); cpu.push(0x1116c1a5); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116c1ab); f_1116a690(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1116c1ac; continue;
 }
 0x1116c1ac => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x1116c289; continue;
 }
 0x1116c1b3 => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x1116c1be; continue; }
  pc = 0x1116c1b8; continue;
 }
 0x1116c1b8 => {
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)) | 0x40u8; cpu.w8(0xffffffffu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116c1c7; continue;
 }
 0x1116c1be => {
  { cpu.sub32(cpu.eax, 0x3u32); }
  if !cpu.zf { pc = 0x1116c1c7; continue; }
  pc = 0x1116c1c3; continue;
 }
 0x1116c1c3 => {
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)) | 0x8u8; cpu.w8(0xffffffffu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116c1c7; continue;
 }
 0x1116c1c7 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1116c1ce); f_1116be50(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8) | 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.sar32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v: u32 = cpu.esi & 0x1fu32; cpu.esi = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xbu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x11188580u32.wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 3u32); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u8 = cpu.and8(cpu.r8(0xbu32.wrapping_add(cpu.ebp)), 0x48u8); cpu.w8(0xbu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  if !cpu.zf { pc = 0x1116c270; continue; }
  pc = 0x1116c1f8; continue;
 }
 0x1116c1f8 => {
  { cpu.and8((cpu.eax as u8), 0x80u8); }
  if cpu.zf { pc = 0x1116c270; continue; }
  pc = 0x1116c1fc; continue;
 }
 0x1116c1fc => {
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.ebp)), 0x2u8); }
  if cpu.zf { pc = 0x1116c270; continue; }
  pc = 0x1116c202; continue;
 }
 0x1116c202 => {
  { let v = 0x2u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1116c20c); f_1116b894(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x1116c225; continue; }
  pc = 0x1116c217; continue;
 }
 0x1116c217 => {
  { cpu.sub32(cpu.r32(0x11186d98u32), 0x83u32); }
  if cpu.zf { pc = 0x1116c270; continue; }
  pc = 0x1116c223; continue;
 }
 0x1116c223 => {
  pc = 0x1116c264; continue;
 }
 0x1116c225 => {
  { let v: u8 = cpu.r8(0x13u32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0x13u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x13u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1116c235); f_1116cadf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1116c252; continue; }
  pc = 0x1116c23c; continue;
 }
 0x1116c23c => {
  { cpu.sub8(cpu.r8(0x13u32.wrapping_add(cpu.ebp)), 0x1au8); }
  if !cpu.zf { pc = 0x1116c252; continue; }
  pc = 0x1116c242; continue;
 }
 0x1116c242 => {
  { let v = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1116c24b); f_1116d9de(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x1116c264; continue; }
  pc = 0x1116c252; continue;
 }
 0x1116c252 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1116c25c); f_1116b894(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x1116c270; continue; }
  pc = 0x1116c264; continue;
 }
 0x1116c264 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1116c26a); f_11166218(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1116c26b; continue;
 }
 0x1116c26b => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x1116c289; continue;
 }
 0x1116c270 => {
  { cpu.sub8(cpu.r8(0xbu32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x1116c287; continue; }
  pc = 0x1116c276; continue;
 }
 0x1116c276 => {
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.ebp)), 0x8u8); }
  if cpu.zf { pc = 0x1116c287; continue; }
  pc = 0x1116c27c; continue;
 }
 0x1116c27c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u8 = cpu.or8(cpu.r8(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))), 0x20u8); cpu.w8(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  pc = 0x1116c287; continue;
 }
 0x1116c287 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  pc = 0x1116c289; continue;
 }
 0x1116c289 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116c28e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116c28e); }
 let mut pc: u32 = 0x1116c28e;
 loop { match pc {
 0x1116c28e => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x111784c0u32; cpu.push(v); }
  { let v = 0x11169044u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x11187064u32); cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if !cpu.zf { pc = 0x1116c2fd; continue; }
  pc = 0x1116c2bf; continue;
 }
 0x1116c2bf => {
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x111781b4u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x11175138u32); cpu.push(0x1116c2d3); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1116c2db; continue; }
  pc = 0x1116c2d7; continue;
 }
 0x1116c2d7 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x1116c2f8; continue;
 }
 0x1116c2db => {
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x111781b0u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x11175134u32); cpu.push(0x1116c2ed); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1116c3c3; continue; }
  pc = 0x1116c2f5; continue;
 }
 0x1116c2f5 => {
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x1116c2f8; continue;
 }
 0x1116c2f8 => {
  { let v: u32 = cpu.eax; cpu.w32(0x11187064u32, v); }
  pc = 0x1116c2fd; continue;
 }
 0x1116c2fd => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x1116c326; continue; }
  pc = 0x1116c302; continue;
 }
 0x1116c302 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if !cpu.zf { pc = 0x1116c30e; continue; }
  pc = 0x1116c309; continue;
 }
 0x1116c309 => {
  { let v: u32 = cpu.r32(0x11186de8u32); cpu.eax = v; }
  pc = 0x1116c30e; continue;
 }
 0x1116c30e => {
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175134u32); cpu.push(0x1116c321); cpu.call(t);
  pc = 0x1116c3c5; continue;
 }
 0x1116c326 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x1116c3c3; continue; }
  pc = 0x1116c32f; continue;
 }
 0x1116c32f => {
  { cpu.sub32(cpu.r32(0x18u32.wrapping_add(cpu.ebp)), cpu.ebx); }
  if !cpu.zf { pc = 0x1116c33c; continue; }
  pc = 0x1116c334; continue;
 }
 0x1116c334 => {
  { let v: u32 = cpu.r32(0x11186df8u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116c33c; continue;
 }
 0x1116c33c => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x8u32; cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x111750d4u32); cpu.push(0x1116c359); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x1116c3c3; continue; }
  pc = 0x1116c360; continue;
 }
 0x1116c360 => {
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x3u32); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) & 0xfcu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.push(0x1116c372); f_1116cab0(cpu);
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esp; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1116c382); f_1116b760(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1116c392; continue;
 }
 0x1116c392 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x1116c3c3; continue; }
  pc = 0x1116c39a; continue;
 }
 0x1116c39a => {
  { let v = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x111750d4u32); cpu.push(0x1116c3af); cpu.call(t);
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x1116c3c3; continue; }
  pc = 0x1116c3b3; continue;
 }
 0x1116c3b3 => {
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x11175138u32); cpu.push(0x1116c3c1); cpu.call(t);
  pc = 0x1116c3c5; continue;
 }
 0x1116c3c3 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1116c3c5; continue;
 }
 0x1116c3c5 => {
  { let v: u32 = 0xffffffccu32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116c387(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116c387); }
 let mut pc: u32 = 0x1116c387;
 loop { match pc {
 0x1116c387 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116c38b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116c38b); }
 let mut pc: u32 = 0x1116c38b;
 loop { match pc {
 0x1116c38b => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.esp = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x1116c3c3; continue; }
  pc = 0x1116c39a; continue;
 }
 0x1116c39a => {
  { let v = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x111750d4u32); cpu.push(0x1116c3af); cpu.call(t);
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x1116c3c3; continue; }
  pc = 0x1116c3b3; continue;
 }
 0x1116c3b3 => {
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x11175138u32); cpu.push(0x1116c3c1); cpu.call(t);
  pc = 0x1116c3c5; continue;
 }
 0x1116c3c3 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1116c3c5; continue;
 }
 0x1116c3c5 => {
  { let v: u32 = 0xffffffccu32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116c3d7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116c3d7); }
 let mut pc: u32 = 0x1116c3d7;
 loop { match pc {
 0x1116c3d7 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x1116c3fa; continue; }
  pc = 0x1116c3e5; continue;
 }
 0x1116c3e5 => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), cpu.ebx); }
  if cpu.zf { pc = 0x1116c3fa; continue; }
  pc = 0x1116c3ea; continue;
 }
 0x1116c3ea => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x1116c400; continue; }
  pc = 0x1116c3f0; continue;
 }
 0x1116c3f0 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x1116c3fa; continue; }
  pc = 0x1116c3f7; continue;
 }
 0x1116c3f7 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1116c3fa; continue;
 }
 0x1116c3fa => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1116c3fc; continue;
 }
 0x1116c3fc => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116c400 => {
  { cpu.sub32(cpu.r32(0x11186de8u32), cpu.ebx); }
  if !cpu.zf { pc = 0x1116c41b; continue; }
  pc = 0x1116c408; continue;
 }
 0x1116c408 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x1116c416; continue; }
  pc = 0x1116c40f; continue;
 }
 0x1116c40f => {
  { let v: u16 = (cpu.eax as u8) as u16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1116c416; continue;
 }
 0x1116c416 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x1116c3fc; continue;
 }
 0x1116c41b => {
  { let v: u32 = cpu.r32(0x11183e28u32); cpu.ecx = v; }
  { let v: u32 = (cpu.eax as u8) as u32; cpu.eax = v; }
  { cpu.and8(cpu.r8(0x1u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))), 0x80u8); }
  if cpu.zf { pc = 0x1116c478; continue; }
  pc = 0x1116c42b; continue;
 }
 0x1116c42b => {
  { let v: u32 = cpu.r32(0x11184034u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1116c45f; continue; }
  pc = 0x1116c435; continue;
 }
 0x1116c435 => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1116c469; continue; }
  pc = 0x1116c43a; continue;
 }
 0x1116c43a => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), cpu.ebx); }
  { let v: u8 = (!cpu.zf) as u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x9u32; cpu.push(v); }
  { let v = cpu.r32(0x11186df8u32); cpu.push(v); }
  let t = cpu.r32(0x111750d4u32); cpu.push(0x1116c456); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.r32(0x11184034u32); cpu.eax = v; }
  if !cpu.zf { pc = 0x1116c3fc; continue; }
  pc = 0x1116c45f; continue;
 }
 0x1116c45f => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), cpu.eax); }
  if cpu.cf { pc = 0x1116c469; continue; }
  pc = 0x1116c464; continue;
 }
 0x1116c464 => {
  { cpu.sub8(cpu.r8(0x1u32.wrapping_add(cpu.esi)), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x1116c3fc; continue; }
  pc = 0x1116c469; continue;
 }
 0x1116c469 => {
  { let v: u32 = 0x2au32; cpu.w32(0x11186d94u32, v); }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x1116c3fc; continue;
 }
 0x1116c478 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), cpu.ebx); }
  { let v: u8 = (!cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x9u32; cpu.push(v); }
  { let v = cpu.r32(0x11186df8u32); cpu.push(v); }
  let t = cpu.r32(0x111750d4u32); cpu.push(0x1116c495); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1116c416; continue; }
  pc = 0x1116c49d; continue;
 }
 0x1116c49d => {
  pc = 0x1116c469; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116c49f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116c49f); }
 let mut pc: u32 = 0x1116c49f;
 loop { match pc {
 0x1116c49f => {
  { cpu.sub32(cpu.r32(0x11184034u32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1116c4b6; continue; }
  pc = 0x1116c4a8; continue;
 }
 0x1116c4a8 => {
  { let v = 0x8u32; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x1116c4b3); f_111667de(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116c4b6 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x11183e28u32); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.and32(cpu.eax, 0x8u32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116c4d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116c4d0); }
 let mut pc: u32 = 0x1116c4d0;
 loop { match pc {
 0x1116c4d0 => {
  { cpu.sub8((cpu.ecx as u8), 0x40u8); }
  if !cpu.cf { pc = 0x1116c4ea; continue; }
  pc = 0x1116c4d5; continue;
 }
 0x1116c4d5 => {
  { cpu.sub8((cpu.ecx as u8), 0x20u8); }
  if !cpu.cf { pc = 0x1116c4e0; continue; }
  pc = 0x1116c4da; continue;
 }
 0x1116c4da => {
  { let v: u32 = cpu.shld32(cpu.edx, cpu.eax, (cpu.ecx & 0xff)); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, (cpu.ecx & 0xff)); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116c4e0 => {
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8) & 0x1fu8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.shl32(cpu.edx, (cpu.ecx & 0xff)); cpu.edx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116c4ea => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.xor32(cpu.edx, cpu.edx); cpu.edx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116c4ef(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116c4ef); }
 let mut pc: u32 = 0x1116c4ef;
 loop { match pc {
 0x1116c4ef => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0xffffffffu32); }
  { let v = cpu.esi; cpu.push(v); }
  if cpu.zf { pc = 0x1116c53b; continue; }
  pc = 0x1116c4fa; continue;
 }
 0x1116c4fa => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and8((cpu.eax as u8), 0x1u8); }
  if !cpu.zf { pc = 0x1116c50d; continue; }
  pc = 0x1116c505; continue;
 }
 0x1116c505 => {
  { cpu.and8((cpu.eax as u8), 0x80u8); }
  if cpu.zf { pc = 0x1116c53b; continue; }
  pc = 0x1116c509; continue;
 }
 0x1116c509 => {
  { cpu.and8((cpu.eax as u8), 0x2u8); }
  if !cpu.zf { pc = 0x1116c53b; continue; }
  pc = 0x1116c50d; continue;
 }
 0x1116c50d => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esi)), 0x0u32); }
  if !cpu.zf { pc = 0x1116c51a; continue; }
  pc = 0x1116c513; continue;
 }
 0x1116c513 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1116c519); f_1116badb(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1116c51a; continue;
 }
 0x1116c51a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x8u32.wrapping_add(cpu.esi))); }
  if !cpu.zf { pc = 0x1116c52a; continue; }
  pc = 0x1116c521; continue;
 }
 0x1116c521 => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.esi)), 0x0u32); }
  if !cpu.zf { pc = 0x1116c53b; continue; }
  pc = 0x1116c527; continue;
 }
 0x1116c527 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x1116c52a; continue;
 }
 0x1116c52a => {
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.esi)), 0x40u8); }
  if cpu.zf { pc = 0x1116c541; continue; }
  pc = 0x1116c530; continue;
 }
 0x1116c530 => {
  { let v: u32 = cpu.dec32(cpu.r32(0x0u32.wrapping_add(cpu.esi))); cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x1116c547; continue; }
  pc = 0x1116c538; continue;
 }
 0x1116c538 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x1116c53b; continue;
 }
 0x1116c53b => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x1116c53e; continue;
 }
 0x1116c53e => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116c541 => {
  { let v: u32 = cpu.dec32(cpu.r32(0x0u32.wrapping_add(cpu.esi))); cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1116c547; continue;
 }
 0x1116c547 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x4u32.wrapping_add(cpu.esi))); cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.eax as u8) & 0xefu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8) | 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, 0xffu32); cpu.eax = v; }
  pc = 0x1116c53e; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116c55d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116c55d); }
 let mut pc: u32 = 0x1116c55d;
 loop { match pc {
 0x1116c55d => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x5cu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = 0xffffffa4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffd0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116c598; continue;
 }
 0x1116c598 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), 0x20u8); }
  if cpu.zf { pc = 0x1116c5ae; continue; }
  pc = 0x1116c59f; continue;
 }
 0x1116c59f => {
  { cpu.sub8((cpu.ecx as u8), 0x9u8); }
  if cpu.zf { pc = 0x1116c5ae; continue; }
  pc = 0x1116c5a4; continue;
 }
 0x1116c5a4 => {
  { cpu.sub8((cpu.ecx as u8), 0xau8); }
  if cpu.zf { pc = 0x1116c5ae; continue; }
  pc = 0x1116c5a9; continue;
 }
 0x1116c5a9 => {
  { cpu.sub8((cpu.ecx as u8), 0xdu8); }
  if !cpu.zf { pc = 0x1116c5b1; continue; }
  pc = 0x1116c5ae; continue;
 }
 0x1116c5ae => {
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x1116c598; continue;
 }
 0x1116c5b1 => {
  { let v = 0x4u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x1116c5b4; continue;
 }
 0x1116c5b4 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.eax, 0xbu32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1116c837; continue; }
  pc = 0x1116c5c0; continue;
 }
 0x1116c5c0 => {
  pc = cpu.r32(0x1116c9feu32.wrapping_add(cpu.eax.wrapping_mul(4))); continue;
 }
 0x1116c5c7 => {
  { cpu.sub8((cpu.ebx as u8), 0x31u8); }
  if (cpu.sf != cpu.of) { pc = 0x1116c5d8; continue; }
  pc = 0x1116c5cc; continue;
 }
 0x1116c5cc => {
  { cpu.sub8((cpu.ebx as u8), 0x39u8); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1116c5d8; continue; }
  pc = 0x1116c5d1; continue;
 }
 0x1116c5d1 => {
  { let v = 0x3u32; cpu.push(v); }
  pc = 0x1116c7f5; continue;
 }
 0x1116c5d8 => {
  { cpu.sub8((cpu.ebx as u8), cpu.r8(0x11184038u32)); }
  if !cpu.zf { pc = 0x1116c5e7; continue; }
  pc = 0x1116c5e0; continue;
 }
 0x1116c5e0 => {
  { let v = 0x5u32; cpu.push(v); }
  pc = 0x1116c82d; continue;
 }
 0x1116c5e7 => {
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, 0x2bu32); cpu.eax = v; }
  if cpu.zf { pc = 0x1116c60d; continue; }
  pc = 0x1116c5ef; continue;
 }
 0x1116c5ef => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x1116c601; continue; }
  pc = 0x1116c5f3; continue;
 }
 0x1116c5f3 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x3u32); cpu.eax = v; }
  if !cpu.zf { pc = 0x1116c8d0; continue; }
  pc = 0x1116c5fc; continue;
 }
 0x1116c5fc => {
  pc = 0x1116c690; continue;
 }
 0x1116c601 => {
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = 0x8000u32; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x1116c5b4; continue;
 }
 0x1116c60d => {
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x1116c5b4; continue;
 }
 0x1116c616 => {
  { cpu.sub8((cpu.ebx as u8), 0x31u8); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  if (cpu.sf != cpu.of) { pc = 0x1116c623; continue; }
  pc = 0x1116c61e; continue;
 }
 0x1116c61e => {
  { cpu.sub8((cpu.ebx as u8), 0x39u8); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1116c5d1; continue; }
  pc = 0x1116c623; continue;
 }
 0x1116c623 => {
  { cpu.sub8((cpu.ebx as u8), cpu.r8(0x11184038u32)); }
  if cpu.zf { pc = 0x1116c6eb; continue; }
  pc = 0x1116c62f; continue;
 }
 0x1116c62f => {
  { cpu.sub8((cpu.ebx as u8), 0x2bu8); }
  if cpu.zf { pc = 0x1116c665; continue; }
  pc = 0x1116c634; continue;
 }
 0x1116c634 => {
  { cpu.sub8((cpu.ebx as u8), 0x2du8); }
  if cpu.zf { pc = 0x1116c665; continue; }
  pc = 0x1116c639; continue;
 }
 0x1116c639 => {
  { cpu.sub8((cpu.ebx as u8), 0x30u8); }
  if cpu.zf { pc = 0x1116c690; continue; }
  pc = 0x1116c63e; continue;
 }
 0x1116c63e => {
  { cpu.sub8((cpu.ebx as u8), 0x43u8); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1116c8d0; continue; }
  pc = 0x1116c647; continue;
 }
 0x1116c647 => {
  { cpu.sub8((cpu.ebx as u8), 0x45u8); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1116c65e; continue; }
  pc = 0x1116c64c; continue;
 }
 0x1116c64c => {
  { cpu.sub8((cpu.ebx as u8), 0x63u8); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1116c8d0; continue; }
  pc = 0x1116c655; continue;
 }
 0x1116c655 => {
  { cpu.sub8((cpu.ebx as u8), 0x65u8); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1116c8d0; continue; }
  pc = 0x1116c65e; continue;
 }
 0x1116c65e => {
  { let v = 0x6u32; cpu.push(v); }
  pc = 0x1116c82d; continue;
 }
 0x1116c665 => {
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v = 0xbu32; cpu.push(v); }
  pc = 0x1116c82d; continue;
 }
 0x1116c66d => {
  { cpu.sub8((cpu.ebx as u8), 0x31u8); }
  if (cpu.sf != cpu.of) { pc = 0x1116c67b; continue; }
  pc = 0x1116c672; continue;
 }
 0x1116c672 => {
  { cpu.sub8((cpu.ebx as u8), 0x39u8); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1116c5d1; continue; }
  pc = 0x1116c67b; continue;
 }
 0x1116c67b => {
  { cpu.sub8((cpu.ebx as u8), cpu.r8(0x11184038u32)); }
  if cpu.zf { pc = 0x1116c5e0; continue; }
  pc = 0x1116c687; continue;
 }
 0x1116c687 => {
  { cpu.sub8((cpu.ebx as u8), 0x30u8); }
  if !cpu.zf { pc = 0x1116c845; continue; }
  pc = 0x1116c690; continue;
 }
 0x1116c690 => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  pc = 0x1116c5b4; continue;
 }
 0x1116c697 => {
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116c69a; continue;
 }
 0x1116c69a => {
  { cpu.sub32(cpu.r32(0x11184034u32), cpu.edx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1116c6b3; continue; }
  pc = 0x1116c6a2; continue;
 }
 0x1116c6a2 => {
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116c6ac); f_111667de(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  pc = 0x1116c6c1; continue;
 }
 0x1116c6b3 => {
  { let v: u32 = cpu.r32(0x11183e28u32); cpu.ecx = v; }
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & cpu.esi; cpu.eax = v; }
  pc = 0x1116c6c1; continue;
 }
 0x1116c6c1 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1116c6e3; continue; }
  pc = 0x1116c6c5; continue;
 }
 0x1116c6c5 => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x19u32); }
  if !cpu.cf { pc = 0x1116c6db; continue; }
  pc = 0x1116c6cb; continue;
 }
 0x1116c6cb => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ebx as u8).wrapping_sub(0x30u8); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1116c6de; continue;
 }
 0x1116c6db => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116c6de; continue;
 }
 0x1116c6de => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x1116c69a; continue;
 }
 0x1116c6e3 => {
  { cpu.sub8((cpu.ebx as u8), cpu.r8(0x11184038u32)); }
  if !cpu.zf { pc = 0x1116c752; continue; }
  pc = 0x1116c6eb; continue;
 }
 0x1116c6eb => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x1116c5b4; continue;
 }
 0x1116c6f2 => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x1116c70b; continue; }
  pc = 0x1116c6fe; continue;
 }
 0x1116c6fe => {
  { cpu.sub8((cpu.ebx as u8), 0x30u8); }
  if !cpu.zf { pc = 0x1116c70b; continue; }
  pc = 0x1116c703; continue;
 }
 0x1116c703 => {
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x1116c6fe; continue;
 }
 0x1116c70b => {
  { cpu.sub32(cpu.r32(0x11184034u32), cpu.edx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1116c724; continue; }
  pc = 0x1116c713; continue;
 }
 0x1116c713 => {
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116c71d); f_111667de(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  pc = 0x1116c732; continue;
 }
 0x1116c724 => {
  { let v: u32 = cpu.r32(0x11183e28u32); cpu.ecx = v; }
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & cpu.esi; cpu.eax = v; }
  pc = 0x1116c732; continue;
 }
 0x1116c732 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1116c752; continue; }
  pc = 0x1116c736; continue;
 }
 0x1116c736 => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x19u32); }
  if !cpu.cf { pc = 0x1116c74d; continue; }
  pc = 0x1116c73c; continue;
 }
 0x1116c73c => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ebx as u8).wrapping_sub(0x30u8); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1116c74d; continue;
 }
 0x1116c74d => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x1116c70b; continue;
 }
 0x1116c752 => {
  { cpu.sub8((cpu.ebx as u8), 0x2bu8); }
  if cpu.zf { pc = 0x1116c665; continue; }
  pc = 0x1116c75b; continue;
 }
 0x1116c75b => {
  { cpu.sub8((cpu.ebx as u8), 0x2du8); }
  if cpu.zf { pc = 0x1116c665; continue; }
  pc = 0x1116c764; continue;
 }
 0x1116c764 => {
  pc = 0x1116c63e; continue;
 }
 0x1116c769 => {
  { cpu.sub32(cpu.r32(0x11184034u32), cpu.edx); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1116c785; continue; }
  pc = 0x1116c774; continue;
 }
 0x1116c774 => {
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116c77e); f_111667de(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  pc = 0x1116c793; continue;
 }
 0x1116c785 => {
  { let v: u32 = cpu.r32(0x11183e28u32); cpu.ecx = v; }
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & cpu.esi; cpu.eax = v; }
  pc = 0x1116c793; continue;
 }
 0x1116c793 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1116c845; continue; }
  pc = 0x1116c79b; continue;
 }
 0x1116c79b => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x1116c7f6; continue;
 }
 0x1116c79f => {
  { let v: u32 = 0xfffffffeu32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { cpu.sub8((cpu.ebx as u8), 0x31u8); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  if (cpu.sf != cpu.of) { pc = 0x1116c7af; continue; }
  pc = 0x1116c7aa; continue;
 }
 0x1116c7aa => {
  { cpu.sub8((cpu.ebx as u8), 0x39u8); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1116c7f3; continue; }
  pc = 0x1116c7af; continue;
 }
 0x1116c7af => {
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, 0x2bu32); cpu.eax = v; }
  if cpu.zf { pc = 0x1116c82b; continue; }
  pc = 0x1116c7b7; continue;
 }
 0x1116c7b7 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x1116c81f; continue; }
  pc = 0x1116c7bb; continue;
 }
 0x1116c7bb => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x3u32); cpu.eax = v; }
  if !cpu.zf { pc = 0x1116c8d3; continue; }
  pc = 0x1116c7c4; continue;
 }
 0x1116c7c4 => {
  { let v = 0x8u32; cpu.push(v); }
  pc = 0x1116c82d; continue;
 }
 0x1116c7c8 => {
  { let v: u32 = cpu.edx; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116c7cb; continue;
 }
 0x1116c7cb => {
  { cpu.sub8((cpu.ebx as u8), 0x30u8); }
  if !cpu.zf { pc = 0x1116c7d5; continue; }
  pc = 0x1116c7d0; continue;
 }
 0x1116c7d0 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x1116c7cb; continue;
 }
 0x1116c7d5 => {
  { cpu.sub8((cpu.ebx as u8), 0x31u8); }
  if (cpu.sf != cpu.of) { pc = 0x1116c8d0; continue; }
  pc = 0x1116c7de; continue;
 }
 0x1116c7de => {
  { cpu.sub8((cpu.ebx as u8), 0x39u8); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1116c8d0; continue; }
  pc = 0x1116c7e7; continue;
 }
 0x1116c7e7 => {
  pc = 0x1116c7f3; continue;
 }
 0x1116c7e9 => {
  { cpu.sub8((cpu.ebx as u8), 0x31u8); }
  if (cpu.sf != cpu.of) { pc = 0x1116c7fc; continue; }
  pc = 0x1116c7ee; continue;
 }
 0x1116c7ee => {
  { cpu.sub8((cpu.ebx as u8), 0x39u8); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1116c7fc; continue; }
  pc = 0x1116c7f3; continue;
 }
 0x1116c7f3 => {
  { let v = 0x9u32; cpu.push(v); }
  pc = 0x1116c7f5; continue;
 }
 0x1116c7f5 => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x1116c7f6; continue;
 }
 0x1116c7f6 => {
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  pc = 0x1116c5b4; continue;
 }
 0x1116c7fc => {
  { cpu.sub8((cpu.ebx as u8), 0x30u8); }
  if !cpu.zf { pc = 0x1116c845; continue; }
  pc = 0x1116c801; continue;
 }
 0x1116c801 => {
  pc = 0x1116c7c4; continue;
 }
 0x1116c803 => {
  { cpu.sub32(cpu.r32(0x20u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x1116c833; continue; }
  pc = 0x1116c809; continue;
 }
 0x1116c809 => {
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v: u32 = cpu.sub32(cpu.eax, 0x2bu32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x1116c82b; continue; }
  pc = 0x1116c817; continue;
 }
 0x1116c817 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x1116c8d3; continue; }
  pc = 0x1116c81f; continue;
 }
 0x1116c81f => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v = 0x7u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x1116c5b4; continue;
 }
 0x1116c82b => {
  { let v = 0x7u32; cpu.push(v); }
  pc = 0x1116c82d; continue;
 }
 0x1116c82d => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x1116c5b4; continue;
 }
 0x1116c833 => {
  { let v = 0xau32; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x1116c837; continue;
 }
 0x1116c837 => {
  { cpu.sub32(cpu.eax, 0xau32); }
  if cpu.zf { pc = 0x1116c8d5; continue; }
  pc = 0x1116c840; continue;
 }
 0x1116c840 => {
  pc = 0x1116c5b4; continue;
 }
 0x1116c845 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  pc = 0x1116c8d5; continue;
 }
 0x1116c84d => {
  { let v: u32 = 0x1u32; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x1116c856; continue;
 }
 0x1116c856 => {
  { cpu.sub32(cpu.r32(0x11184034u32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1116c86e; continue; }
  pc = 0x1116c85f; continue;
 }
 0x1116c85f => {
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116c86a); f_111667de(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1116c87d; continue;
 }
 0x1116c86e => {
  { let v: u32 = cpu.r32(0x11183e28u32); cpu.ecx = v; }
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x4u32; cpu.eax = v; }
  pc = 0x1116c87d; continue;
 }
 0x1116c87d => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1116c89d; continue; }
  pc = 0x1116c881; continue;
 }
 0x1116c881 => {
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0xffffffd0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x1450u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1116c898; continue; }
  pc = 0x1116c893; continue;
 }
 0x1116c893 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x1116c856; continue;
 }
 0x1116c898 => {
  { let v: u32 = 0x1451u32; cpu.esi = v; }
  pc = 0x1116c89d; continue;
 }
 0x1116c89d => {
  { let v: u32 = cpu.esi; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116c8a0; continue;
 }
 0x1116c8a0 => {
  { cpu.sub32(cpu.r32(0x11184034u32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1116c8b8; continue; }
  pc = 0x1116c8a9; continue;
 }
 0x1116c8a9 => {
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116c8b4); f_111667de(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1116c8c7; continue;
 }
 0x1116c8b8 => {
  { let v: u32 = cpu.r32(0x11183e28u32); cpu.ecx = v; }
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x4u32; cpu.eax = v; }
  pc = 0x1116c8c7; continue;
 }
 0x1116c8c7 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1116c8d0; continue; }
  pc = 0x1116c8cb; continue;
 }
 0x1116c8cb => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x1116c8a0; continue;
 }
 0x1116c8d0 => {
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  pc = 0x1116c8d5; continue;
 }
 0x1116c8d3 => {
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  pc = 0x1116c8d5; continue;
 }
 0x1116c8d5 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if cpu.zf { pc = 0x1116c9bd; continue; }
  pc = 0x1116c8e4; continue;
 }
 0x1116c8e4 => {
  { let v = 0x18u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), cpu.eax); }
  if (cpu.cf || cpu.zf) { pc = 0x1116c901; continue; }
  pc = 0x1116c8ec; continue;
 }
 0x1116c8ec => {
  { cpu.sub8(cpu.r8(0xffffffbbu32.wrapping_add(cpu.ebp)), 0x5u8); }
  if (cpu.sf != cpu.of) { pc = 0x1116c8f5; continue; }
  pc = 0x1116c8f2; continue;
 }
 0x1116c8f2 => {
  { let v: u8 = cpu.inc8(cpu.r8(0xffffffbbu32.wrapping_add(cpu.ebp))); cpu.w8(0xffffffbbu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116c8f5; continue;
 }
 0x1116c8f5 => {
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116c904; continue;
 }
 0x1116c901 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x1116c904; continue;
 }
 0x1116c904 => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if (cpu.cf || cpu.zf) { pc = 0x1116c9b3; continue; }
  pc = 0x1116c90e; continue;
 }
 0x1116c90e => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); }
  if !cpu.zf { pc = 0x1116c91c; continue; }
  pc = 0x1116c914; continue;
 }
 0x1116c914 => {
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116c90e; continue;
 }
 0x1116c91c => {
  { let v: u32 = 0xffffffc0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffa4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116c92c); f_1116d43d(cpu);
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)), cpu.ecx); }
  if (cpu.sf == cpu.of) { pc = 0x1116c93b; continue; }
  pc = 0x1116c939; continue;
 }
 0x1116c939 => {
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  pc = 0x1116c93b; continue;
 }
 0x1116c93b => {
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)), cpu.ecx); }
  if !cpu.zf { pc = 0x1116c946; continue; }
  pc = 0x1116c943; continue;
 }
 0x1116c943 => {
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x18u32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  pc = 0x1116c946; continue;
 }
 0x1116c946 => {
  { cpu.sub32(cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)), cpu.ecx); }
  if !cpu.zf { pc = 0x1116c94e; continue; }
  pc = 0x1116c94b; continue;
 }
 0x1116c94b => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.r32(0x1cu32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  pc = 0x1116c94e; continue;
 }
 0x1116c94e => {
  { cpu.sub32(cpu.eax, 0x1450u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1116c985; continue; }
  pc = 0x1116c955; continue;
 }
 0x1116c955 => {
  { let v: u32 = 0x1u32; cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116c95c; continue;
 }
 0x1116c95c => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  pc = 0x1116c968; continue;
 }
 0x1116c968 => {
  { cpu.sub32(cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x1116c9ce; continue; }
  pc = 0x1116c96e; continue;
 }
 0x1116c96e => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = 0x7fffu32; cpu.eax = v; }
  { let v: u32 = 0x80000000u32; cpu.esi = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = 0x2u32; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116c9e3; continue;
 }
 0x1116c985 => {
  { cpu.sub32(cpu.eax, 0xffffebb0u32); }
  if (cpu.sf == cpu.of) { pc = 0x1116c995; continue; }
  pc = 0x1116c98c; continue;
 }
 0x1116c98c => {
  { let v: u32 = 0x1u32; cpu.w32(0xffffffd0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116c95c; continue;
 }
 0x1116c995 => {
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffc0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116c9a2); f_1116dd44(cpu);
  { let v: u32 = cpu.r32(0xffffffc0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffc2u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xffffffc6u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xffffffcau32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1116c968; continue;
 }
 0x1116c9b3 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x1116c968; continue;
 }
 0x1116c9bd => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = 0x4u32; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116c9e3; continue;
 }
 0x1116c9ce => {
  { cpu.sub32(cpu.r32(0xffffffd0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x1116c9e3; continue; }
  pc = 0x1116c9d4; continue;
 }
 0x1116c9d4 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116c9e3; continue;
 }
 0x1116c9e3 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x6u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x2u32.wrapping_add(cpu.ecx), v); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0xau32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u16 = (cpu.edx as u16); cpu.w16(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116c9fe(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116c9fe); }
 let mut pc: u32 = 0x1116c9fe;
 loop { match pc {
 0x1116c9fe => {
  { let v: u32 = 0xc6161116u32; cpu.ebp = v; }
  { cpu.push(0x2b); }
  { let v: u32 = cpu.adc32(cpu.r32(0xffffffc6u32.wrapping_add(cpu.ebp)), cpu.ebp); cpu.w32(0xffffffc6u32.wrapping_add(cpu.ebp), v); }
  { cpu.push(0x2b); }
  { let v: u32 = cpu.adc32(cpu.r32(0xf21116c6u32.wrapping_add(cpu.edi)), cpu.edx); cpu.w32(0xf21116c6u32.wrapping_add(cpu.edi), v); }
  cpu.call(0x1116ca0f); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116ca2e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116ca2e); }
 let mut pc: u32 = 0x1116ca2e;
 loop { match pc {
 0x1116ca2e => {
  { cpu.sub32(cpu.r32(0x111886a0u32), 0x0u32); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11186dbcu32); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  if cpu.zf { pc = 0x1116caa5; continue; }
  pc = 0x1116ca40; continue;
 }
 0x1116ca40 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x1116ca5f; continue; }
  pc = 0x1116ca44; continue;
 }
 0x1116ca44 => {
  { cpu.sub32(cpu.r32(0x11186dc4u32), cpu.esi); }
  if cpu.zf { pc = 0x1116caa5; continue; }
  pc = 0x1116ca4c; continue;
 }
 0x1116ca4c => {
  cpu.push(0x1116ca51); f_1116ddff(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1116caa5; continue; }
  pc = 0x1116ca55; continue;
 }
 0x1116ca55 => {
  { let v: u32 = cpu.r32(0x11186dbcu32); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1116caa5; continue; }
  pc = 0x1116ca5f; continue;
 }
 0x1116ca5f => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x1116caa5; continue; }
  pc = 0x1116ca67; continue;
 }
 0x1116ca67 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1116ca6d); f_11167410(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x1116ca70; continue;
 }
 0x1116ca70 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1116caa5; continue; }
  pc = 0x1116ca76; continue;
 }
 0x1116ca76 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116ca7c); f_11167410(cpu);
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if (cpu.cf || cpu.zf) { pc = 0x1116ca98; continue; }
  pc = 0x1116ca81; continue;
 }
 0x1116ca81 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edi.wrapping_mul(1))), 0x3du8); }
  if !cpu.zf { pc = 0x1116ca98; continue; }
  pc = 0x1116ca89; continue;
 }
 0x1116ca89 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116ca91); f_1116ddc0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1116ca9d; continue; }
  pc = 0x1116ca98; continue;
 }
 0x1116ca98 => {
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  pc = 0x1116ca70; continue;
 }
 0x1116ca9d => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.eax).wrapping_add(cpu.edi.wrapping_mul(1)); cpu.eax = v; }
  pc = 0x1116caa7; continue;
 }
 0x1116caa5 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1116caa7; continue;
 }
 0x1116caa7 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116cab0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116cab0); }
 let mut pc: u32 = 0x1116cab0;
 loop { match pc {
 0x1116cab0 => {
  { let v = cpu.ecx; cpu.push(v); }
  { cpu.sub32(cpu.eax, 0x1000u32); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  if cpu.cf { pc = 0x1116cad0; continue; }
  pc = 0x1116cabc; continue;
 }
 0x1116cabc => {
  { let v: u32 = cpu.ecx.wrapping_sub(0x1000u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(0x1000u32); cpu.eax = v; }
  { cpu.and32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), cpu.eax); }
  { cpu.sub32(cpu.eax, 0x1000u32); }
  if !cpu.cf { pc = 0x1116cabc; continue; }
  pc = 0x1116cad0; continue;
 }
 0x1116cad0 => {
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { cpu.and32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), cpu.eax); }
  { let v: u32 = cpu.ecx; cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116cadf(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116cadf); }
 let mut pc: u32 = 0x1116cadf;
 loop { match pc {
 0x1116cadf => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.sub32(cpu.esi, cpu.r32(0x11188680u32)); }
  if !cpu.cf { pc = 0x1116ccbc; continue; }
  pc = 0x1116caf7; continue;
 }
 0x1116caf7 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.esi & 0x1fu32; cpu.esi = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 5u32); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 3u32); cpu.esi = v; }
  { let v: u32 = 0x11188580u32.wrapping_add(cpu.eax.wrapping_mul(4)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x11188580u32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.edx as u8), 0x1u8); }
  if cpu.zf { pc = 0x1116ccbc; continue; }
  pc = 0x1116cb1e; continue;
 }
 0x1116cb1e => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), 0x0u32); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  if cpu.zf { pc = 0x1116cb94; continue; }
  pc = 0x1116cb2d; continue;
 }
 0x1116cb2d => {
  { cpu.and8((cpu.edx as u8), 0x2u8); }
  if !cpu.zf { pc = 0x1116cb94; continue; }
  pc = 0x1116cb32; continue;
 }
 0x1116cb32 => {
  { cpu.and8((cpu.edx as u8), 0x48u8); }
  if cpu.zf { pc = 0x1116cb54; continue; }
  pc = 0x1116cb37; continue;
 }
 0x1116cb37 => {
  { let v: u8 = cpu.r8(0x5u32.wrapping_add(cpu.eax)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0xau8); }
  if cpu.zf { pc = 0x1116cb54; continue; }
  pc = 0x1116cb3e; continue;
 }
 0x1116cb3e => {
  { let v: u32 = cpu.dec32(cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0xau8; cpu.w8(0x5u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  pc = 0x1116cb54; continue;
 }
 0x1116cb54 => {
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.push(v); }
  let t = cpu.r32(0x11175048u32); cpu.push(0x1116cb69); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1116cba7; continue; }
  pc = 0x1116cb6d; continue;
 }
 0x1116cb6d => {
  let t = cpu.r32(0x1117509cu32); cpu.push(0x1116cb73); cpu.call(t);
  { let v = 0x5u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.zf { pc = 0x1116cb8f; continue; }
  pc = 0x1116cb7a; continue;
 }
 0x1116cb7a => {
  { let v: u32 = 0x9u32; cpu.w32(0x11186d94u32, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x11186d98u32, v); }
  pc = 0x1116cccd; continue;
 }
 0x1116cb8f => {
  { cpu.sub32(cpu.eax, 0x6du32); }
  if !cpu.zf { pc = 0x1116cb9b; continue; }
  pc = 0x1116cb94; continue;
 }
 0x1116cb94 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1116ccd0; continue;
 }
 0x1116cb9b => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116cba1); f_1116a690(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1116cccd; continue;
 }
 0x1116cba7 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)).wrapping_add(cpu.edx); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), 0x80u8); }
  if cpu.zf { pc = 0x1116ccb7; continue; }
  pc = 0x1116cbbf; continue;
 }
 0x1116cbbf => {
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x1116cbcc; continue; }
  pc = 0x1116cbc3; continue;
 }
 0x1116cbc3 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edi)), 0xau8); }
  if !cpu.zf { pc = 0x1116cbcc; continue; }
  pc = 0x1116cbc8; continue;
 }
 0x1116cbc8 => {
  { let v: u8 = (cpu.eax as u8) | 0x4u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x1116cbce; continue;
 }
 0x1116cbcc => {
  { let v: u8 = (cpu.eax as u8) & 0xfbu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x1116cbce; continue;
 }
 0x1116cbce => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  if !cpu.cf { pc = 0x1116ccb1; continue; }
  pc = 0x1116cbe6; continue;
 }
 0x1116cbe6 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0x1au8); }
  if cpu.zf { pc = 0x1116cca1; continue; }
  pc = 0x1116cbf3; continue;
 }
 0x1116cbf3 => {
  { cpu.sub8((cpu.eax as u8), 0xdu8); }
  if cpu.zf { pc = 0x1116cc02; continue; }
  pc = 0x1116cbf7; continue;
 }
 0x1116cbf7 => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116cc93; continue;
 }
 0x1116cc02 => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), cpu.ecx); }
  if !cpu.cf { pc = 0x1116cc20; continue; }
  pc = 0x1116cc08; continue;
 }
 0x1116cc08 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0xau8); }
  if !cpu.zf { pc = 0x1116cc17; continue; }
  pc = 0x1116cc11; continue;
 }
 0x1116cc11 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)).wrapping_add(0x2u32); cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116cc75; continue;
 }
 0x1116cc17 => {
  { let v: u8 = 0xdu8; cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116cc93; continue;
 }
 0x1116cc20 => {
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.push(v); }
  let t = cpu.r32(0x11175048u32); cpu.push(0x1116cc3a); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1116cc48; continue; }
  pc = 0x1116cc3e; continue;
 }
 0x1116cc3e => {
  let t = cpu.r32(0x1117509cu32); cpu.push(0x1116cc44); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1116cc8f; continue; }
  pc = 0x1116cc48; continue;
 }
 0x1116cc48 => {
  { cpu.sub32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x1116cc8f; continue; }
  pc = 0x1116cc4e; continue;
 }
 0x1116cc4e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))), 0x48u8); }
  if cpu.zf { pc = 0x1116cc6a; continue; }
  pc = 0x1116cc57; continue;
 }
 0x1116cc57 => {
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0xau8); }
  if cpu.zf { pc = 0x1116cc75; continue; }
  pc = 0x1116cc5e; continue;
 }
 0x1116cc5e => {
  { let v: u8 = 0xdu8; cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x5u32.wrapping_add(cpu.ecx).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  pc = 0x1116cc93; continue;
 }
 0x1116cc6a => {
  { cpu.sub32(cpu.edi, cpu.r32(0xcu32.wrapping_add(cpu.ebp))); }
  if !cpu.zf { pc = 0x1116cc7a; continue; }
  pc = 0x1116cc6f; continue;
 }
 0x1116cc6f => {
  { cpu.sub8(cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)), 0xau8); }
  if !cpu.zf { pc = 0x1116cc7a; continue; }
  pc = 0x1116cc75; continue;
 }
 0x1116cc75 => {
  { let v: u8 = 0xau8; cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x1116cc92; continue;
 }
 0x1116cc7a => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1116cc86); f_1116b894(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub8(cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)), 0xau8); }
  if cpu.zf { pc = 0x1116cc93; continue; }
  pc = 0x1116cc8f; continue;
 }
 0x1116cc8f => {
  { let v: u8 = 0xdu8; cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x1116cc92; continue;
 }
 0x1116cc92 => {
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x1116cc93; continue;
 }
 0x1116cc93 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), cpu.ecx); }
  if cpu.cf { pc = 0x1116cbe6; continue; }
  pc = 0x1116cc9f; continue;
 }
 0x1116cc9f => {
  pc = 0x1116ccb1; continue;
 }
 0x1116cca1 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.esi = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), 0x40u8); }
  if !cpu.zf { pc = 0x1116ccb1; continue; }
  pc = 0x1116ccad; continue;
 }
 0x1116ccad => {
  { let v: u8 = (cpu.eax as u8) | 0x2u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x1116ccb1; continue;
 }
 0x1116ccb1 => {
  { let v: u32 = cpu.sub32(cpu.edi, cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116ccb7; continue;
 }
 0x1116ccb7 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x1116ccd0; continue;
 }
 0x1116ccbc => {
  { let v: u32 = cpu.r32(0x11186d98u32) & 0x0u32; cpu.w32(0x11186d98u32, v); }
  { let v: u32 = 0x9u32; cpu.w32(0x11186d94u32, v); }
  pc = 0x1116cccd; continue;
 }
 0x1116cccd => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x1116ccd0; continue;
 }
 0x1116ccd0 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116ccd5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116ccd5); }
 let mut pc: u32 = 0x1116ccd5;
 loop { match pc {
 0x1116ccd5 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1116cce6); f_1116ce6e(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub32(cpu.esi, cpu.r32(0x1118731cu32)); }
  { let v: u32 = cpu.esi; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x1116ce62; continue; }
  pc = 0x1116ccf8; continue;
 }
 0x1116ccf8 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x1116ce58; continue; }
  pc = 0x1116cd02; continue;
 }
 0x1116cd02 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = 0x11184828u32; cpu.eax = v; }
  pc = 0x1116cd09; continue;
 }
 0x1116cd09 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), cpu.esi); }
  if cpu.zf { pc = 0x1116cd7f; continue; }
  pc = 0x1116cd0d; continue;
 }
 0x1116cd0d => {
  { let v: u32 = cpu.eax.wrapping_add(0x30u32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { cpu.sub32(cpu.eax, 0x11184918u32); }
  if (cpu.sf != cpu.of) { pc = 0x1116cd09; continue; }
  pc = 0x1116cd18; continue;
 }
 0x1116cd18 => {
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x1117513cu32); cpu.push(0x1116cd23); cpu.call(t);
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x1116ce50; continue; }
  pc = 0x1116cd2c; continue;
 }
 0x1116cd2c => {
  { let v = 0x40u32; cpu.push(v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = 0x11187440u32; cpu.edi = v; }
  { cpu.sub32(cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)), 0x1u32); }
  { let v: u32 = cpu.esi; cpu.w32(0x1118731cu32, v); }
  { cpu.stos(4, true); }
  { cpu.stos(1, false); }
  { let v: u32 = cpu.ebx; cpu.w32(0x11187544u32, v); }
  if (cpu.cf || cpu.zf) { pc = 0x1116ce3e; continue; }
  pc = 0x1116cd4f; continue;
 }
 0x1116cd4f => {
  { cpu.sub8(cpu.r8(0xffffffeeu32.wrapping_add(cpu.ebp)), 0x0u8); }
  if cpu.zf { pc = 0x1116ce14; continue; }
  pc = 0x1116cd59; continue;
 }
 0x1116cd59 => {
  { let v: u32 = 0xffffffefu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x1116cd5c; continue;
 }
 0x1116cd5c => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x1116ce14; continue; }
  pc = 0x1116cd66; continue;
 }
 0x1116cd66 => {
  { let v: u32 = cpu.r8(0xffffffffu32.wrapping_add(cpu.ecx)) as u32; cpu.eax = v; }
  { let v: u32 = (cpu.edx as u8) as u32; cpu.edx = v; }
  pc = 0x1116cd6d; continue;
 }
 0x1116cd6d => {
  { cpu.sub32(cpu.eax, cpu.edx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1116ce08; continue; }
  pc = 0x1116cd75; continue;
 }
 0x1116cd75 => {
  { let v: u8 = cpu.r8(0x11187441u32.wrapping_add(cpu.eax)) | 0x4u8; cpu.w8(0x11187441u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x1116cd6d; continue;
 }
 0x1116cd7f => {
  { let v = 0x40u32; cpu.push(v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = 0x11187440u32; cpu.edi = v; }
  { cpu.stos(4, true); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.edx.wrapping_mul(2)); cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.shl32(cpu.esi, 4u32); cpu.esi = v; }
  { cpu.stos(1, false); }
  { let v: u32 = 0x11184838u32.wrapping_add(cpu.esi); cpu.ebx = v; }
  pc = 0x1116cd9b; continue;
 }
 0x1116cd9b => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ebx)), 0x0u8); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  if cpu.zf { pc = 0x1116cdce; continue; }
  pc = 0x1116cda2; continue;
 }
 0x1116cda2 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.ecx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x1116cdce; continue; }
  pc = 0x1116cda9; continue;
 }
 0x1116cda9 => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)) as u32; cpu.eax = v; }
  { let v: u32 = (cpu.edx as u8) as u32; cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1116cdc7; continue; }
  pc = 0x1116cdb3; continue;
 }
 0x1116cdb3 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x11184820u32.wrapping_add(cpu.edx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  pc = 0x1116cdbc; continue;
 }
 0x1116cdbc => {
  { let v: u8 = cpu.r8(0x11187441u32.wrapping_add(cpu.eax)) | (cpu.edx as u8); cpu.w8(0x11187441u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if (cpu.cf || cpu.zf) { pc = 0x1116cdbc; continue; }
  pc = 0x1116cdc7; continue;
 }
 0x1116cdc7 => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), 0x0u8); }
  if !cpu.zf { pc = 0x1116cda2; continue; }
  pc = 0x1116cdce; continue;
 }
 0x1116cdce => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx.wrapping_add(0x8u32); cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x4u32); }
  if cpu.cf { pc = 0x1116cd9b; continue; }
  pc = 0x1116cdda; continue;
 }
 0x1116cdda => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x1118732cu32, v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x1118731cu32, v); }
  cpu.push(0x1116cdf2); f_1116ceb8(cpu);
  { let v: u32 = 0x1118482cu32.wrapping_add(cpu.esi); cpu.esi = v; }
  { let v: u32 = 0x11187320u32; cpu.edi = v; }
  { cpu.movs(4, false); }
  { cpu.movs(4, false); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x11187544u32, v); }
  { cpu.movs(4, false); }
  pc = 0x1116ce5d; continue;
 }
 0x1116ce08 => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub8(cpu.r8(0xffffffffu32.wrapping_add(cpu.ecx)), 0x0u8); }
  if !cpu.zf { pc = 0x1116cd5c; continue; }
  pc = 0x1116ce14; continue;
 }
 0x1116ce14 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x1116ce17; continue;
 }
 0x1116ce17 => {
  { let v: u8 = cpu.r8(0x11187441u32.wrapping_add(cpu.eax)) | 0x8u8; cpu.w8(0x11187441u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffu32); }
  if cpu.cf { pc = 0x1116ce17; continue; }
  pc = 0x1116ce26; continue;
 }
 0x1116ce26 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1116ce2c); f_1116ceb8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x11187544u32, v); }
  { let v: u32 = 0x1u32; cpu.w32(0x1118732cu32, v); }
  pc = 0x1116ce44; continue;
 }
 0x1116ce3e => {
  { let v: u32 = cpu.ebx; cpu.w32(0x1118732cu32, v); }
  pc = 0x1116ce44; continue;
 }
 0x1116ce44 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x11187320u32; cpu.edi = v; }
  { cpu.stos(4, false); }
  { cpu.stos(4, false); }
  { cpu.stos(4, false); }
  pc = 0x1116ce5d; continue;
 }
 0x1116ce50 => {
  { cpu.sub32(cpu.r32(0x11187068u32), cpu.ebx); }
  if cpu.zf { pc = 0x1116ce66; continue; }
  pc = 0x1116ce58; continue;
 }
 0x1116ce58 => {
  cpu.push(0x1116ce5d); f_1116ceeb(cpu);
  pc = 0x1116ce5d; continue;
 }
 0x1116ce5d => {
  cpu.push(0x1116ce62); f_1116cf14(cpu);
  pc = 0x1116ce62; continue;
 }
 0x1116ce62 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1116ce69; continue;
 }
 0x1116ce66 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x1116ce69; continue;
 }
 0x1116ce69 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116ce6e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116ce6e); }
 let mut pc: u32 = 0x1116ce6e;
 loop { match pc {
 0x1116ce6e => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x11187068u32) & 0x0u32; cpu.w32(0x11187068u32, v); }
  { cpu.sub32(cpu.eax, 0xfffffffeu32); }
  if !cpu.zf { pc = 0x1116ce8e; continue; }
  pc = 0x1116ce7e; continue;
 }
 0x1116ce7e => {
  { let v: u32 = 0x1u32; cpu.w32(0x11187068u32, v); }
  pc = cpu.r32(0x11175144u32); continue;
 }
 0x1116ce8e => {
  { cpu.sub32(cpu.eax, 0xfffffffdu32); }
  if !cpu.zf { pc = 0x1116cea3; continue; }
  pc = 0x1116ce93; continue;
 }
 0x1116ce93 => {
  { let v: u32 = 0x1u32; cpu.w32(0x11187068u32, v); }
  pc = cpu.r32(0x11175140u32); continue;
 }
 0x1116cea3 => {
  { cpu.sub32(cpu.eax, 0xfffffffcu32); }
  if !cpu.zf { pc = 0x1116ceb7; continue; }
  pc = 0x1116cea8; continue;
 }
 0x1116cea8 => {
  { let v: u32 = cpu.r32(0x11186df8u32); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x11187068u32, v); }
  pc = 0x1116ceb7; continue;
 }
 0x1116ceb7 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116ceb8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116ceb8); }
 let mut pc: u32 = 0x1116ceb8;
 loop { match pc {
 0x1116ceb8 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, 0x3a4u32); cpu.eax = v; }
  if cpu.zf { pc = 0x1116cee5; continue; }
  pc = 0x1116cec3; continue;
 }
 0x1116cec3 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x4u32); cpu.eax = v; }
  if cpu.zf { pc = 0x1116cedf; continue; }
  pc = 0x1116cec8; continue;
 }
 0x1116cec8 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0xdu32); cpu.eax = v; }
  if cpu.zf { pc = 0x1116ced9; continue; }
  pc = 0x1116cecd; continue;
 }
 0x1116cecd => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x1116ced3; continue; }
  pc = 0x1116ced0; continue;
 }
 0x1116ced0 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116ced3 => {
  { let v: u32 = 0x404u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116ced9 => {
  { let v: u32 = 0x412u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116cedf => {
  { let v: u32 = 0x804u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116cee5 => {
  { let v: u32 = 0x411u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116ceeb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116ceeb); }
 let mut pc: u32 = 0x1116ceeb;
 loop { match pc {
 0x1116ceeb => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x40u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x11187440u32; cpu.edi = v; }
  { cpu.stos(4, true); }
  { cpu.stos(1, false); }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = 0x11187320u32; cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1118731cu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x1118732cu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x11187544u32, v); }
  { cpu.stos(4, false); }
  { cpu.stos(4, false); }
  { cpu.stos(4, false); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116cf14(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116cf14); }
 let mut pc: u32 = 0x1116cf14;
 loop { match pc {
 0x1116cf14 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x514u32); cpu.esp = v; }
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x1118731cu32); cpu.push(v); }
  let t = cpu.r32(0x1117513cu32); cpu.push(0x1116cf2e); cpu.call(t);
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x1116d04d; continue; }
  pc = 0x1116cf37; continue;
 }
 0x1116cf37 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x100u32; cpu.esi = v; }
  pc = 0x1116cf3e; continue;
 }
 0x1116cf3e => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xfffffeecu32.wrapping_add(cpu.ebp).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.cf { pc = 0x1116cf3e; continue; }
  pc = 0x1116cf4a; continue;
 }
 0x1116cf4a => {
  { let v: u8 = cpu.r8(0xfffffff2u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = 0x20u8; cpu.w8(0xfffffeecu32.wrapping_add(cpu.ebp), v); }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x1116cf8f; continue; }
  pc = 0x1116cf58; continue;
 }
 0x1116cf58 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0xfffffff3u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  pc = 0x1116cf5d; continue;
 }
 0x1116cf5d => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.edx)) as u32; cpu.ecx = v; }
  { let v: u32 = (cpu.eax as u8) as u32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1116cf84; continue; }
  pc = 0x1116cf67; continue;
 }
 0x1116cf67 => {
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.eax); cpu.ecx = v; }
  { let v: u32 = 0xfffffeecu32.wrapping_add(cpu.ebp).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = 0x20202020u32; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.stos(4, true); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.stos(1, true); }
  pc = 0x1116cf84; continue;
 }
 0x1116cf84 => {
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.edx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if !cpu.zf { pc = 0x1116cf5d; continue; }
  pc = 0x1116cf8d; continue;
 }
 0x1116cf8d => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x1116cf8f; continue;
 }
 0x1116cf8f => {
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0xfffffaecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.r32(0x11187544u32); cpu.push(v); }
  { let v = cpu.r32(0x1118731cu32); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffeecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x1116cfb3); f_1116c28e(cpu);
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0xfffffdecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.r32(0x1118731cu32); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffeecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x11187544u32); cpu.push(v); }
  cpu.push(0x1116cfd7); f_1116911c(cpu);
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0xfffffcecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.r32(0x1118731cu32); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffeecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x200u32; cpu.push(v); }
  { let v = cpu.r32(0x11187544u32); cpu.push(v); }
  cpu.push(0x1116cfff); f_1116911c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x5cu32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0xfffffaecu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x1116d00a; continue;
 }
 0x1116d00a => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { cpu.and8((cpu.edx as u8), 0x1u8); }
  if cpu.zf { pc = 0x1116d028; continue; }
  pc = 0x1116d012; continue;
 }
 0x1116d012 => {
  { let v: u8 = cpu.r8(0x11187441u32.wrapping_add(cpu.eax)) | 0x10u8; cpu.w8(0x11187441u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0xfffffdecu32.wrapping_add(cpu.ebp).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  pc = 0x1116d020; continue;
 }
 0x1116d020 => {
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x11187340u32.wrapping_add(cpu.eax), v); }
  pc = 0x1116d044; continue;
 }
 0x1116d028 => {
  { cpu.and8((cpu.edx as u8), 0x2u8); }
  if cpu.zf { pc = 0x1116d03d; continue; }
  pc = 0x1116d02d; continue;
 }
 0x1116d02d => {
  { let v: u8 = cpu.r8(0x11187441u32.wrapping_add(cpu.eax)) | 0x20u8; cpu.w8(0x11187441u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0xfffffcecu32.wrapping_add(cpu.ebp).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  pc = 0x1116d020; continue;
 }
 0x1116d03d => {
  { let v: u8 = cpu.r8(0x11187340u32.wrapping_add(cpu.eax)) & 0x0u8; cpu.w8(0x11187340u32.wrapping_add(cpu.eax), v); }
  pc = 0x1116d044; continue;
 }
 0x1116d044 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.cf { pc = 0x1116d00a; continue; }
  pc = 0x1116d04b; continue;
 }
 0x1116d04b => {
  pc = 0x1116d096; continue;
 }
 0x1116d04d => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x100u32; cpu.esi = v; }
  pc = 0x1116d054; continue;
 }
 0x1116d054 => {
  { cpu.sub32(cpu.eax, 0x41u32); }
  if cpu.cf { pc = 0x1116d072; continue; }
  pc = 0x1116d059; continue;
 }
 0x1116d059 => {
  { cpu.sub32(cpu.eax, 0x5au32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1116d072; continue; }
  pc = 0x1116d05e; continue;
 }
 0x1116d05e => {
  { let v: u8 = cpu.r8(0x11187441u32.wrapping_add(cpu.eax)) | 0x10u8; cpu.w8(0x11187441u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8).wrapping_add(0x20u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  pc = 0x1116d06a; continue;
 }
 0x1116d06a => {
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x11187340u32.wrapping_add(cpu.eax), v); }
  pc = 0x1116d091; continue;
 }
 0x1116d072 => {
  { cpu.sub32(cpu.eax, 0x61u32); }
  if cpu.cf { pc = 0x1116d08a; continue; }
  pc = 0x1116d077; continue;
 }
 0x1116d077 => {
  { cpu.sub32(cpu.eax, 0x7au32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1116d08a; continue; }
  pc = 0x1116d07c; continue;
 }
 0x1116d07c => {
  { let v: u8 = cpu.r8(0x11187441u32.wrapping_add(cpu.eax)) | 0x20u8; cpu.w8(0x11187441u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8).wrapping_sub(0x20u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  pc = 0x1116d06a; continue;
 }
 0x1116d08a => {
  { let v: u8 = cpu.r8(0x11187340u32.wrapping_add(cpu.eax)) & 0x0u8; cpu.w8(0x11187340u32.wrapping_add(cpu.eax), v); }
  pc = 0x1116d091; continue;
 }
 0x1116d091 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.cf { pc = 0x1116d054; continue; }
  pc = 0x1116d096; continue;
 }
 0x1116d096 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116d099(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116d099); }
 let mut pc: u32 = 0x1116d099;
 loop { match pc {
 0x1116d099 => {
  { cpu.sub32(cpu.r32(0x111886a4u32), 0x0u32); }
  if !cpu.zf { pc = 0x1116d0b4; continue; }
  pc = 0x1116d0a2; continue;
 }
 0x1116d0a2 => {
  { let v = 0xfffffffdu32; cpu.push(v); }
  cpu.push(0x1116d0a9); f_1116ccd5(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x111886a4u32, v); }
  pc = 0x1116d0b4; continue;
 }
 0x1116d0b4 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116d0b5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116d0b5); }
 let mut pc: u32 = 0x1116d0b5;
 loop { match pc {
 0x1116d0b5 => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x1116d0c4); f_1116d0c8(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116d0c8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116d0c8); }
 let mut pc: u32 = 0x1116d0c8;
 loop { match pc {
 0x1116d0c8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x108u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x1116d12b; continue; }
  pc = 0x1116d0d9; continue;
 }
 0x1116d0d9 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1116d0df); f_1116d199(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x1116d0fd; continue; }
  pc = 0x1116d0e4; continue;
 }
 0x1116d0e4 => {
  { let v: u32 = 0xfu32; cpu.w32(0x11186d98u32, v); }
  { let v: u32 = 0xdu32; cpu.w32(0x11186d94u32, v); }
  pc = 0x1116d0f8; continue;
 }
 0x1116d0f8 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1116d0fa; continue;
 }
 0x1116d0fa => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116d0fd => {
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u8 = cpu.r8(0xbu32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0xbu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffef8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u8 = (cpu.ebx as u8).wrapping_add(0x40u8); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v = 0x104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0x3au8; cpu.w8(0x9u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0x2eu8; cpu.w8(0xau32.wrapping_add(cpu.ebp), v); }
  let t = cpu.r32(0x111750f4u32); cpu.push(0x1116d129); cpu.call(t);
  pc = 0x1116d13d; continue;
 }
 0x1116d12b => {
  { let v: u32 = 0xfffffef8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x104u32; cpu.push(v); }
  let t = cpu.r32(0x111750f8u32); cpu.push(0x1116d13d); cpu.call(t);
  pc = 0x1116d13d; continue;
 }
 0x1116d13d => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1116d0f8; continue; }
  pc = 0x1116d141; continue;
 }
 0x1116d141 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x104u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1116d0f8; continue; }
  pc = 0x1116d149; continue;
 }
 0x1116d149 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x1116d171; continue; }
  pc = 0x1116d150; continue;
 }
 0x1116d150 => {
  { cpu.sub32(cpu.eax, cpu.r32(0x10u32.wrapping_add(cpu.ebp))); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1116d158; continue; }
  pc = 0x1116d155; continue;
 }
 0x1116d155 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x1116d158; continue;
 }
 0x1116d158 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116d15e); f_111631dd(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x1116d185; continue; }
  pc = 0x1116d165; continue;
 }
 0x1116d165 => {
  { let v: u32 = 0xcu32; cpu.w32(0x11186d94u32, v); }
  pc = 0x1116d0f8; continue;
 }
 0x1116d171 => {
  { cpu.sub32(cpu.eax, cpu.r32(0x10u32.wrapping_add(cpu.ebp))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1116d185; continue; }
  pc = 0x1116d176; continue;
 }
 0x1116d176 => {
  { let v: u32 = 0x22u32; cpu.w32(0x11186d94u32, v); }
  pc = 0x1116d0f8; continue;
 }
 0x1116d185 => {
  { let v: u32 = 0xfffffef8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1116d192); f_11167520(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1116d0fa; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116d199(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116d199); }
 let mut pc: u32 = 0x1116d199;
 loop { match pc {
 0x1116d199 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1116d1c7; continue; }
  pc = 0x1116d1a3; continue;
 }
 0x1116d1a3 => {
  { let v: u8 = cpu.r8(0xbu32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0xbu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x40u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u8 = 0x3au8; cpu.w8(0x9u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0x5cu8; cpu.w8(0xau32.wrapping_add(cpu.ebp), v); }
  let t = cpu.r32(0x111750a8u32); cpu.push(0x1116d1be); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1116d1cc; continue; }
  pc = 0x1116d1c2; continue;
 }
 0x1116d1c2 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if cpu.zf { pc = 0x1116d1cc; continue; }
  pc = 0x1116d1c7; continue;
 }
 0x1116d1c7 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116d1cc => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116d1d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116d1d0); }
 let mut pc: u32 = 0x1116d1d0;
 loop { match pc {
 0x1116d1d0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { cpu.sub32(cpu.r32(0x11186de8u32), 0x0u32); }
  { let v = cpu.ebx; cpu.push(v); }
  if !cpu.zf { pc = 0x1116d1fb; continue; }
  pc = 0x1116d1de; continue;
 }
 0x1116d1de => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x61u32); }
  if (cpu.sf != cpu.of) { pc = 0x1116d299; continue; }
  pc = 0x1116d1ea; continue;
 }
 0x1116d1ea => {
  { cpu.sub32(cpu.eax, 0x7au32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1116d299; continue; }
  pc = 0x1116d1f3; continue;
 }
 0x1116d1f3 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x20u32); cpu.eax = v; }
  pc = 0x1116d299; continue;
 }
 0x1116d1fb => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0x100u32); }
  if (cpu.sf == cpu.of) { pc = 0x1116d22e; continue; }
  pc = 0x1116d206; continue;
 }
 0x1116d206 => {
  { cpu.sub32(cpu.r32(0x11184034u32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1116d21b; continue; }
  pc = 0x1116d20f; continue;
 }
 0x1116d20f => {
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1116d217); f_111667de(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1116d226; continue;
 }
 0x1116d21b => {
  { let v: u32 = cpu.r32(0x11183e28u32); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x2u32; cpu.eax = v; }
  pc = 0x1116d226; continue;
 }
 0x1116d226 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1116d22e; continue; }
  pc = 0x1116d22a; continue;
 }
 0x1116d22a => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  pc = 0x1116d299; continue;
 }
 0x1116d22e => {
  { let v: u32 = cpu.r32(0x11183e28u32); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 8u32); cpu.eax = v; }
  { let v: u32 = (cpu.eax as u8) as u32; cpu.ecx = v; }
  { cpu.and8(cpu.r8(0x1u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(2))), 0x80u8); }
  if cpu.zf { pc = 0x1116d251; continue; }
  pc = 0x1116d243; continue;
 }
 0x1116d243 => {
  { let v: u8 = cpu.r8(0xau32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0xau32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x9u32.wrapping_add(cpu.ebp), v); }
  { let v = 0x2u32; cpu.push(v); }
  pc = 0x1116d25a; continue;
 }
 0x1116d251 => {
  { let v: u8 = cpu.r8(0x9u32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0x9u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v = 0x1u32; cpu.push(v); }
  pc = 0x1116d25a; continue;
 }
 0x1116d25a => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x3u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x200u32; cpu.push(v); }
  { let v = cpu.r32(0x11186de8u32); cpu.push(v); }
  cpu.push(0x1116d27a); f_1116911c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x20u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1116d22a; continue; }
  pc = 0x1116d281; continue;
 }
 0x1116d281 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x1116d28c; continue; }
  pc = 0x1116d286; continue;
 }
 0x1116d286 => {
  { let v: u32 = cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  pc = 0x1116d299; continue;
 }
 0x1116d28c => {
  { let v: u32 = cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  { let v: u32 = cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)) as u32; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 8u32); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.ecx); cpu.eax = v; }
  pc = 0x1116d299; continue;
 }
 0x1116d299 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116d2a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116d2a0); }
 let mut pc: u32 = 0x1116d2a0;
 loop { match pc {
 0x1116d2a0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx); cpu.ecx = v; }
  pc = 0x1116d2b4; continue;
 }
 0x1116d2b4 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.or8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x1116d2c1; continue; }
  pc = 0x1116d2ba; continue;
 }
 0x1116d2ba => {
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let index = cpu.eax; let at = (0x0u32.wrapping_add(cpu.esp)).wrapping_add((((index as i32) >> 5) as u32).wrapping_mul(4)); let bit = index & 31; let a = cpu.r32(at); cpu.cf = (a >> bit) & 1 != 0; cpu.w32(at, a | (1 << bit)); }
  pc = 0x1116d2b4; continue;
 }
 0x1116d2c1 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  pc = 0x1116d2c4; continue;
 }
 0x1116d2c4 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.or8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x1116d2d4; continue; }
  pc = 0x1116d2ca; continue;
 }
 0x1116d2ca => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let index = cpu.eax; let at = (0x0u32.wrapping_add(cpu.esp)).wrapping_add((((index as i32) >> 5) as u32).wrapping_mul(4)); let bit = index & 31; let a = cpu.r32(at); cpu.cf = (a >> bit) & 1 != 0;  }
  if !cpu.cf { pc = 0x1116d2c4; continue; }
  pc = 0x1116d2d1; continue;
 }
 0x1116d2d1 => {
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.esi); cpu.eax = v; }
  pc = 0x1116d2d4; continue;
 }
 0x1116d2d4 => {
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116d2da(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116d2da); }
 let mut pc: u32 = 0x1116d2da;
 loop { match pc {
 0x1116d2da => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0x1118706cu32), cpu.ebx); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.zf { pc = 0x1116d329; continue; }
  pc = 0x1116d2e7; continue;
 }
 0x1116d2e7 => {
  { let v = 0x111784fcu32; cpu.push(v); }
  let t = cpu.r32(0x11175148u32); cpu.push(0x1116d2f2); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x1116d35f; continue; }
  pc = 0x1116d2f8; continue;
 }
 0x1116d2f8 => {
  { let v: u32 = cpu.r32(0x111750b4u32); cpu.esi = v; }
  { let v = 0x111784f0u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x1116d306); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.eax; cpu.w32(0x1118706cu32, v); }
  if cpu.zf { pc = 0x1116d35f; continue; }
  pc = 0x1116d30f; continue;
 }
 0x1116d30f => {
  { let v = 0x111784e0u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x1116d317); cpu.call(t);
  { let v = 0x111784ccu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x11187070u32, v); }
  let t = cpu.esi; cpu.push(0x1116d324); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x11187074u32, v); }
  pc = 0x1116d329; continue;
 }
 0x1116d329 => {
  { let v: u32 = cpu.r32(0x11187070u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1116d348; continue; }
  pc = 0x1116d332; continue;
 }
 0x1116d332 => {
  let t = cpu.eax; cpu.push(0x1116d334); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x1116d348; continue; }
  pc = 0x1116d33a; continue;
 }
 0x1116d33a => {
  { let v: u32 = cpu.r32(0x11187074u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1116d348; continue; }
  pc = 0x1116d343; continue;
 }
 0x1116d343 => {
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.eax; cpu.push(0x1116d346); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x1116d348; continue;
 }
 0x1116d348 => {
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x1118706cu32); cpu.push(0x1116d35b); cpu.call(t);
  pc = 0x1116d35b; continue;
 }
 0x1116d35b => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116d35f => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1116d35b; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116d363(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116d363); }
 let mut pc: u32 = 0x1116d363;
 loop { match pc {
 0x1116d363 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.edx); }
  if cpu.cf { pc = 0x1116d379; continue; }
  pc = 0x1116d375; continue;
 }
 0x1116d375 => {
  { cpu.sub32(cpu.ecx, cpu.esi); }
  if !cpu.cf { pc = 0x1116d37c; continue; }
  pc = 0x1116d379; continue;
 }
 0x1116d379 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x1116d37c; continue;
 }
 0x1116d37c => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116d384(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116d384); }
 let mut pc: u32 = 0x1116d384;
 loop { match pc {
 0x1116d384 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x1116d398); f_1116d363(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1116d3b6; continue; }
  pc = 0x1116d39f; continue;
 }
 0x1116d39f => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(v); }
  cpu.push(0x1116d3ac); f_1116d363(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1116d3b6; continue; }
  pc = 0x1116d3b3; continue;
 }
 0x1116d3b3 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x8u32.wrapping_add(cpu.esi))); cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x1116d3b6; continue;
 }
 0x1116d3b6 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(v); }
  cpu.push(0x1116d3c4); f_1116d363(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1116d3ce; continue; }
  pc = 0x1116d3cb; continue;
 }
 0x1116d3cb => {
  { let v: u32 = cpu.inc32(cpu.r32(0x8u32.wrapping_add(cpu.esi))); cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x1116d3ce; continue;
 }
 0x1116d3ce => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(v); }
  cpu.push(0x1116d3dc); f_1116d363(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116d3e2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116d3e2); }
 let mut pc: u32 = 0x1116d3e2;
 loop { match pc {
 0x1116d3e2 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edi.wrapping_mul(1)); cpu.esi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 31u32); cpu.ecx = v; }
  { let v: u32 = cpu.esi | cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.shr32(cpu.edx, 31u32); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 1u32); cpu.ecx = v; }
  { let v: u32 = cpu.or32(cpu.ecx, cpu.edx); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116d410(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116d410); }
 let mut pc: u32 = 0x1116d410;
 loop { match pc {
 0x1116d410 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 31u32); cpu.esi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 1u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx | cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.edi, 31u32); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 1u32); cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.edx, 1u32); cpu.edx = v; }
  { let v: u32 = cpu.or32(cpu.ecx, cpu.edi); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116d43d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116d43d); }
 let mut pc: u32 = 0x1116d43d;
 loop { match pc {
 0x1116d43d => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x404eu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  if (cpu.cf || cpu.zf) { pc = 0x1116d4b1; continue; }
  pc = 0x1116d460; continue;
 }
 0x1116d460 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116d464; continue;
 }
 0x1116d464 => {
  { let v: u32 = cpu.ebx; cpu.esi = v; }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { cpu.movs(4, false); }
  { cpu.movs(4, false); }
  { let v = cpu.ebx; cpu.push(v); }
  { cpu.movs(4, false); }
  cpu.push(0x1116d472); f_1116d3e2(cpu);
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1116d478); f_1116d3e2(cpu);
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1116d482); f_1116d384(cpu);
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1116d488); f_1116d3e2(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1116d4a3); f_1116d384(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x1cu32); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x8u32.wrapping_add(cpu.ebp))); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.dec32(cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x1116d464; continue; }
  pc = 0x1116d4ae; continue;
 }
 0x1116d4ae => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x1116d4b1; continue;
 }
 0x1116d4b1 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebx)), cpu.edx); }
  if !cpu.zf { pc = 0x1116d4de; continue; }
  pc = 0x1116d4b6; continue;
 }
 0x1116d4b6 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.shr32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.shr32(cpu.esi, 16u32); cpu.esi = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 16u32); cpu.ecx = v; }
  { let v: u32 = cpu.esi | cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)).wrapping_add(0xfff0u32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x1116d4b1; continue;
 }
 0x1116d4de => {
  { let v: u32 = 0x8000u32; cpu.esi = v; }
  pc = 0x1116d4e3; continue;
 }
 0x1116d4e3 => {
  { cpu.and32(cpu.r32(0x8u32.wrapping_add(cpu.ebx)), cpu.esi); }
  if !cpu.zf { pc = 0x1116d4f8; continue; }
  pc = 0x1116d4e8; continue;
 }
 0x1116d4e8 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1116d4ee); f_1116d3e2(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)).wrapping_add(0xffffu32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1116d4e3; continue;
 }
 0x1116d4f8 => {
  { let v: u16 = cpu.r16(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0xau32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116d504(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116d504); }
 let mut pc: u32 = 0x1116d504;
 loop { match pc {
 0x1116d504 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x1cu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = 0x7fffu32; cpu.esi = v; }
  { let v: u32 = cpu.ecx & 0x8000u32; cpu.ecx = v; }
  { let v: u32 = cpu.eax & cpu.esi; cpu.eax = v; }
  { cpu.and16((cpu.ecx as u16), (cpu.ecx as u16)); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u8 = 0xccu8; cpu.w8(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0xccu8; cpu.w8(0xffffffe5u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0xccu8; cpu.w8(0xffffffe6u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0xccu8; cpu.w8(0xffffffe7u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0xccu8; cpu.w8(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0xccu8; cpu.w8(0xffffffe9u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0xccu8; cpu.w8(0xffffffeau32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0xccu8; cpu.w8(0xffffffebu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0xccu8; cpu.w8(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0xccu8; cpu.w8(0xffffffedu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0xfbu8; cpu.w8(0xffffffeeu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0x3fu8; cpu.w8(0xffffffefu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  if cpu.zf { pc = 0x1116d566; continue; }
  pc = 0x1116d560; continue;
 }
 0x1116d560 => {
  { let v: u8 = 0x2du8; cpu.w8(0x2u32.wrapping_add(cpu.ebx), v); }
  pc = 0x1116d56a; continue;
 }
 0x1116d566 => {
  { let v: u8 = 0x20u8; cpu.w8(0x2u32.wrapping_add(cpu.ebx), v); }
  pc = 0x1116d56a; continue;
 }
 0x1116d56a => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { cpu.and16((cpu.edx as u16), (cpu.edx as u16)); }
  if !cpu.zf { pc = 0x1116d590; continue; }
  pc = 0x1116d572; continue;
 }
 0x1116d572 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { pc = 0x1116d590; continue; }
  pc = 0x1116d576; continue;
 }
 0x1116d576 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), cpu.edi); }
  if !cpu.zf { pc = 0x1116d590; continue; }
  pc = 0x1116d57b; continue;
 }
 0x1116d57b => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.ebx)) & 0x0u16; cpu.w16(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = 0x20u8; cpu.w8(0x2u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = 0x1u8; cpu.w8(0x3u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = 0x30u8; cpu.w8(0x4u32.wrapping_add(cpu.ebx), v); }
  pc = 0x1116d78e; continue;
 }
 0x1116d590 => {
  { cpu.sub16((cpu.edx as u16), (cpu.esi as u16)); }
  if !cpu.zf { pc = 0x1116d60f; continue; }
  pc = 0x1116d595; continue;
 }
 0x1116d595 => {
  { let v: u32 = 0x80000000u32; cpu.eax = v; }
  { let v: u16 = 0x1u16; cpu.w16(0x0u32.wrapping_add(cpu.ebx), v); }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if !cpu.zf { pc = 0x1116d5a9; continue; }
  pc = 0x1116d5a3; continue;
 }
 0x1116d5a3 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x1116d5b8; continue; }
  pc = 0x1116d5a9; continue;
 }
 0x1116d5a9 => {
  { cpu.and32(cpu.edi, 0x40000000u32); }
  if !cpu.zf { pc = 0x1116d5b8; continue; }
  pc = 0x1116d5b1; continue;
 }
 0x1116d5b1 => {
  { let v = 0x11178520u32; cpu.push(v); }
  pc = 0x1116d5fe; continue;
 }
 0x1116d5b8 => {
  { cpu.and16((cpu.ecx as u16), (cpu.ecx as u16)); }
  if cpu.zf { pc = 0x1116d5d2; continue; }
  pc = 0x1116d5bd; continue;
 }
 0x1116d5bd => {
  { cpu.sub32(cpu.edi, 0xc0000000u32); }
  if !cpu.zf { pc = 0x1116d5d2; continue; }
  pc = 0x1116d5c5; continue;
 }
 0x1116d5c5 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x1116d5f9; continue; }
  pc = 0x1116d5cb; continue;
 }
 0x1116d5cb => {
  { let v = 0x11178518u32; cpu.push(v); }
  pc = 0x1116d5e1; continue;
 }
 0x1116d5d2 => {
  { cpu.sub32(cpu.edi, cpu.eax); }
  if !cpu.zf { pc = 0x1116d5f9; continue; }
  pc = 0x1116d5d6; continue;
 }
 0x1116d5d6 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x1116d5f9; continue; }
  pc = 0x1116d5dc; continue;
 }
 0x1116d5dc => {
  { let v = 0x11178510u32; cpu.push(v); }
  pc = 0x1116d5e1; continue;
 }
 0x1116d5e1 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116d5ea); f_11167520(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u8 = 0x5u8; cpu.w8(0x3u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1116d5f0; continue;
 }
 0x1116d5f0 => {
  { let v: u32 = cpu.and32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116d767; continue;
 }
 0x1116d5f9 => {
  { let v = 0x11178508u32; cpu.push(v); }
  pc = 0x1116d5fe; continue;
 }
 0x1116d5fe => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116d607); f_11167520(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u8 = 0x6u8; cpu.w8(0x3u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1116d5f0; continue;
 }
 0x1116d60f => {
  { let v: u32 = (cpu.edx as u16) as u32; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 24u32); cpu.ecx = v; }
  { let v: u32 = cpu.imul2_32(cpu.eax, 0x4d10u32); cpu.eax = v; }
  { let v: u32 = cpu.shr32(cpu.esi, 8u32); cpu.esi = v; }
  { let v: u16 = cpu.r16(0xfffffff0u32.wrapping_add(cpu.ebp)) & 0x0u16; cpu.w16(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.ecx = v; }
  { let v: u16 = (cpu.edx as u16); cpu.w16(0xfffffffau32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.imul2_32(cpu.ecx, 0x4du32); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xfffffff6u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xecbced0cu32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.esi, 16u32); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff2u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = (cpu.esi as u16) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116d655); f_1116dd44(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub16(cpu.r16(0xfffffffau32.wrapping_add(cpu.ebp)), 0x3fffu16); }
  if cpu.cf { pc = 0x1116d670; continue; }
  pc = 0x1116d660; continue;
 }
 0x1116d660 => {
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116d66e); f_1116db24(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1116d670; continue;
 }
 0x1116d670 => {
  { cpu.and8(cpu.r8(0x18u32.wrapping_add(cpu.ebp)), 0x1u8); }
  { let v: u16 = (cpu.esi as u16); cpu.w16(0x0u32.wrapping_add(cpu.ebx), v); }
  if cpu.zf { pc = 0x1116d68a; continue; }
  pc = 0x1116d679; continue;
 }
 0x1116d679 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = (cpu.esi as u16) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.eax); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1116d68d; continue; }
  pc = 0x1116d685; continue;
 }
 0x1116d685 => {
  pc = 0x1116d57b; continue;
 }
 0x1116d68a => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  pc = 0x1116d68d; continue;
 }
 0x1116d68d => {
  { cpu.sub32(cpu.edi, 0x15u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1116d695; continue; }
  pc = 0x1116d692; continue;
 }
 0x1116d692 => {
  { let v = 0x15u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x1116d695; continue;
 }
 0x1116d695 => {
  { let v: u32 = cpu.r16(0xfffffffau32.wrapping_add(cpu.ebp)) as u32; cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_sub(0x3ffeu32); cpu.esi = v; }
  { let v: u16 = cpu.r16(0xfffffffau32.wrapping_add(cpu.ebp)) & 0x0u16; cpu.w16(0xfffffffau32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x8u32; cpu.w32(0x1cu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116d6ab; continue;
 }
 0x1116d6ab => {
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116d6b4); f_1116d3e2(cpu);
  { let v: u32 = cpu.dec32(cpu.r32(0x1cu32.wrapping_add(cpu.ebp))); cpu.w32(0x1cu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x1116d6ab; continue; }
  pc = 0x1116d6ba; continue;
 }
 0x1116d6ba => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.sf == cpu.of) { pc = 0x1116d6d5; continue; }
  pc = 0x1116d6be; continue;
 }
 0x1116d6be => {
  { let v: u32 = cpu.neg32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.and32(cpu.esi, 0xffu32); cpu.esi = v; }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1116d6d5; continue; }
  pc = 0x1116d6c8; continue;
 }
 0x1116d6c8 => {
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116d6d1); f_1116d410(cpu);
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x1116d6c8; continue; }
  pc = 0x1116d6d5; continue;
 }
 0x1116d6d5 => {
  { let v: u32 = 0x1u32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.ebp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1116d732; continue; }
  pc = 0x1116d6e2; continue;
 }
 0x1116d6e2 => {
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116d6e5; continue;
 }
 0x1116d6e5 => {
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.esi = v; }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { cpu.movs(4, false); }
  { cpu.movs(4, false); }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { cpu.movs(4, false); }
  cpu.push(0x1116d6f7); f_1116d3e2(cpu);
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116d700); f_1116d3e2(cpu);
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116d70d); f_1116d384(cpu);
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116d716); f_1116d3e2(cpu);
  { let v: u8 = cpu.r8(0xfffffffbu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0xfffffffbu32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0xfffffffbu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x30u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.r32(0x1cu32.wrapping_add(cpu.ebp))); cpu.w32(0x1cu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.dec32(cpu.r32(0x14u32.wrapping_add(cpu.ebp))); cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  if !cpu.zf { pc = 0x1116d6e5; continue; }
  pc = 0x1116d72f; continue;
 }
 0x1116d72f => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x1116d732; continue;
 }
 0x1116d732 => {
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { cpu.sub8((cpu.ecx as u8), 0x35u8); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebx); cpu.ecx = v; }
  if (cpu.sf != cpu.of) { pc = 0x1116d76f; continue; }
  pc = 0x1116d73f; continue;
 }
 0x1116d73f => {
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.cf { pc = 0x1116d752; continue; }
  pc = 0x1116d743; continue;
 }
 0x1116d743 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x39u8); }
  if !cpu.zf { pc = 0x1116d74e; continue; }
  pc = 0x1116d748; continue;
 }
 0x1116d748 => {
  { let v: u8 = 0x30u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  pc = 0x1116d73f; continue;
 }
 0x1116d74e => {
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.cf { pc = 0x1116d756; continue; }
  pc = 0x1116d752; continue;
 }
 0x1116d752 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u16 = cpu.inc16(cpu.r16(0x0u32.wrapping_add(cpu.ebx))); cpu.w16(0x0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x1116d756; continue;
 }
 0x1116d756 => {
  { let v: u8 = cpu.inc8(cpu.r8(0x0u32.wrapping_add(cpu.eax))); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1116d758; continue;
 }
 0x1116d758 => {
  { let v: u8 = (cpu.eax as u8).wrapping_sub((cpu.ebx as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_sub(0x3u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = (cpu.eax as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u8 = cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(1))), 0x0u8); cpu.w8(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(1)), v); }
  pc = 0x1116d767; continue;
 }
 0x1116d767 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x1116d76a; continue;
 }
 0x1116d76a => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116d76f => {
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.cf { pc = 0x1116d77f; continue; }
  pc = 0x1116d773; continue;
 }
 0x1116d773 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x30u8); }
  if !cpu.zf { pc = 0x1116d77b; continue; }
  pc = 0x1116d778; continue;
 }
 0x1116d778 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  pc = 0x1116d76f; continue;
 }
 0x1116d77b => {
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.cf { pc = 0x1116d758; continue; }
  pc = 0x1116d77f; continue;
 }
 0x1116d77f => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.ebx)) & 0x0u16; cpu.w16(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = 0x20u8; cpu.w8(0x2u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = 0x1u8; cpu.w8(0x3u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = 0x30u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1116d78e; continue;
 }
 0x1116d78e => {
  { let v: u8 = cpu.and8(cpu.r8(0x5u32.wrapping_add(cpu.ebx)), 0x0u8); cpu.w8(0x5u32.wrapping_add(cpu.ebx), v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x1116d76a; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116d797(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116d797); }
 let mut pc: u32 = 0x1116d797;
 loop { match pc {
 0x1116d797 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.imul2_32(cpu.esi, cpu.r32(0x14u32.wrapping_add(cpu.esp))); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0xffffffe0u32); }
  { let v: u32 = cpu.esi; cpu.ebx = v; }
  if (!cpu.cf && !cpu.zf) { pc = 0x1116d7b7; continue; }
  pc = 0x1116d7aa; continue;
 }
 0x1116d7aa => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x1116d7b1; continue; }
  pc = 0x1116d7ae; continue;
 }
 0x1116d7ae => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x1116d7b1; continue;
 }
 0x1116d7b1 => {
  { let v: u32 = cpu.esi.wrapping_add(0xfu32); cpu.esi = v; }
  { let v: u32 = cpu.esi & 0xfffffff0u32; cpu.esi = v; }
  pc = 0x1116d7b7; continue;
 }
 0x1116d7b7 => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.esi, 0xffffffe0u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1116d7e8; continue; }
  pc = 0x1116d7be; continue;
 }
 0x1116d7be => {
  { cpu.sub32(cpu.ebx, cpu.r32(0x111842e8u32)); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1116d7d3; continue; }
  pc = 0x1116d7c6; continue;
 }
 0x1116d7c6 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1116d7cc); f_11169c2c(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { pc = 0x1116d7fe; continue; }
  pc = 0x1116d7d3; continue;
 }
 0x1116d7d3 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x8u32; cpu.push(v); }
  { let v = cpu.r32(0x1118869cu32); cpu.push(v); }
  let t = cpu.r32(0x11175090u32); cpu.push(0x1116d7e2); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { pc = 0x1116d80a; continue; }
  pc = 0x1116d7e8; continue;
 }
 0x1116d7e8 => {
  { cpu.sub32(cpu.r32(0x11186f10u32), 0x0u32); }
  if cpu.zf { pc = 0x1116d80a; continue; }
  pc = 0x1116d7f1; continue;
 }
 0x1116d7f1 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1116d7f7); f_111697cc(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x1116d810; continue; }
  pc = 0x1116d7fc; continue;
 }
 0x1116d7fc => {
  pc = 0x1116d7b7; continue;
 }
 0x1116d7fe => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1116d807); f_1116b760(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  pc = 0x1116d80a; continue;
 }
 0x1116d80a => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x1116d80c; continue;
 }
 0x1116d80c => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116d810 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1116d80c; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116d86c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116d86c); }
 let mut pc: u32 = 0x1116d86c;
 loop { match pc {
 0x1116d86c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x1116d8d3; continue; }
  pc = 0x1116d87a; continue;
 }
 0x1116d87a => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x1116d8c4; continue; }
  pc = 0x1116d87e; continue;
 }
 0x1116d87e => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x4u32); cpu.eax = v; }
  if cpu.zf { pc = 0x1116d8c4; continue; }
  pc = 0x1116d883; continue;
 }
 0x1116d883 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x3u32); cpu.eax = v; }
  if cpu.zf { pc = 0x1116d8c4; continue; }
  pc = 0x1116d888; continue;
 }
 0x1116d888 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x4u32); cpu.eax = v; }
  if cpu.zf { pc = 0x1116d8b7; continue; }
  pc = 0x1116d88d; continue;
 }
 0x1116d88d => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x6u32); cpu.eax = v; }
  if cpu.zf { pc = 0x1116d8aa; continue; }
  pc = 0x1116d892; continue;
 }
 0x1116d892 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x1116d89d; continue; }
  pc = 0x1116d895; continue;
 }
 0x1116d895 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x1116d995; continue;
 }
 0x1116d89d => {
  { let v: u32 = cpu.r32(0x11187084u32); cpu.esi = v; }
  { let v: u32 = 0x11187084u32; cpu.eax = v; }
  pc = 0x1116d8de; continue;
 }
 0x1116d8aa => {
  { let v: u32 = cpu.r32(0x11187080u32); cpu.esi = v; }
  { let v: u32 = 0x11187080u32; cpu.eax = v; }
  pc = 0x1116d8de; continue;
 }
 0x1116d8b7 => {
  { let v: u32 = cpu.r32(0x11187088u32); cpu.esi = v; }
  { let v: u32 = 0x11187088u32; cpu.eax = v; }
  pc = 0x1116d8de; continue;
 }
 0x1116d8c4 => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1116d8ca); f_1116d999(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x8u32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1116d8de; continue;
 }
 0x1116d8d3 => {
  { let v: u32 = cpu.r32(0x1118707cu32); cpu.esi = v; }
  { let v: u32 = 0x1118707cu32; cpu.eax = v; }
  pc = 0x1116d8de; continue;
 }
 0x1116d8de => {
  { cpu.sub32(cpu.esi, 0x1u32); }
  if !cpu.zf { pc = 0x1116d8ea; continue; }
  pc = 0x1116d8e3; continue;
 }
 0x1116d8e3 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1116d995; continue;
 }
 0x1116d8ea => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x1116d8f5; continue; }
  pc = 0x1116d8ee; continue;
 }
 0x1116d8ee => {
  { let v = 0x3u32; cpu.push(v); }
  cpu.push(0x1116d8f5); f_111666e2(cpu);
  pc = 0x1116d8f5; continue;
 }
 0x1116d8f5 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x8u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub32(cpu.edi, cpu.ecx); }
  if cpu.zf { pc = 0x1116d907; continue; }
  pc = 0x1116d8fd; continue;
 }
 0x1116d8fd => {
  { cpu.sub32(cpu.edi, 0xbu32); }
  if cpu.zf { pc = 0x1116d907; continue; }
  pc = 0x1116d902; continue;
 }
 0x1116d902 => {
  { cpu.sub32(cpu.edi, 0x4u32); }
  if !cpu.zf { pc = 0x1116d92d; continue; }
  pc = 0x1116d907; continue;
 }
 0x1116d907 => {
  { let v: u32 = cpu.r32(0x11187078u32); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x11187078u32) & 0x0u32; cpu.w32(0x11187078u32, v); }
  { cpu.sub32(cpu.edi, cpu.ecx); }
  if !cpu.zf { pc = 0x1116d95c; continue; }
  pc = 0x1116d918; continue;
 }
 0x1116d918 => {
  { let v: u32 = cpu.r32(0x111849a4u32); cpu.edx = v; }
  { let v: u32 = 0x8cu32; cpu.w32(0x111849a4u32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116d930; continue;
 }
 0x1116d92d => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  pc = 0x1116d930; continue;
 }
 0x1116d930 => {
  { cpu.sub32(cpu.edi, cpu.ecx); }
  if !cpu.zf { pc = 0x1116d95c; continue; }
  pc = 0x1116d934; continue;
 }
 0x1116d934 => {
  { let v: u32 = cpu.r32(0x11184998u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1118499cu32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (cpu.sf == cpu.of) { pc = 0x1116d963; continue; }
  pc = 0x1116d945; continue;
 }
 0x1116d945 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.eax); cpu.ecx = v; }
  { let v: u32 = 0x11184928u32.wrapping_add(cpu.edx.wrapping_mul(4)); cpu.edx = v; }
  pc = 0x1116d951; continue;
 }
 0x1116d951 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)) & 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.edx.wrapping_add(0xcu32); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { pc = 0x1116d951; continue; }
  pc = 0x1116d95a; continue;
 }
 0x1116d95a => {
  pc = 0x1116d963; continue;
 }
 0x1116d95c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)) & 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { cpu.sub32(cpu.edi, cpu.ecx); }
  if !cpu.zf { pc = 0x1116d971; continue; }
  pc = 0x1116d963; continue;
 }
 0x1116d963 => {
  { let v = cpu.r32(0x111849a4u32); cpu.push(v); }
  { let v = 0x8u32; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x1116d96d); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1116d97f; continue;
 }
 0x1116d971 => {
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x1116d974); cpu.call(t);
  { cpu.sub32(cpu.edi, 0xbu32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x1116d97f; continue; }
  pc = 0x1116d97a; continue;
 }
 0x1116d97a => {
  { cpu.sub32(cpu.edi, 0x4u32); }
  if !cpu.zf { pc = 0x1116d992; continue; }
  pc = 0x1116d97f; continue;
 }
 0x1116d97f => {
  { cpu.sub32(cpu.edi, 0x8u32); }
  { let v: u32 = cpu.ebx; cpu.w32(0x11187078u32, v); }
  if !cpu.zf { pc = 0x1116d992; continue; }
  pc = 0x1116d98a; continue;
 }
 0x1116d98a => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x111849a4u32, v); }
  pc = 0x1116d992; continue;
 }
 0x1116d992 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x1116d995; continue;
 }
 0x1116d995 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116d999(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116d999); }
 let mut pc: u32 = 0x1116d999;
 loop { match pc {
 0x1116d999 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x111849a0u32); cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0x11184924u32), cpu.edx); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x11184920u32; cpu.eax = v; }
  if cpu.zf { pc = 0x1116d9c7; continue; }
  pc = 0x1116d9b1; continue;
 }
 0x1116d9b1 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.esi = v; }
  { let v: u32 = 0x11184920u32.wrapping_add(cpu.esi.wrapping_mul(4)); cpu.esi = v; }
  pc = 0x1116d9bb; continue;
 }
 0x1116d9bb => {
  { let v: u32 = cpu.eax.wrapping_add(0xcu32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if !cpu.cf { pc = 0x1116d9c7; continue; }
  pc = 0x1116d9c2; continue;
 }
 0x1116d9c2 => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.eax)), cpu.edx); }
  if !cpu.zf { pc = 0x1116d9bb; continue; }
  pc = 0x1116d9c7; continue;
 }
 0x1116d9c7 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = 0x11184920u32.wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.cf { pc = 0x1116d9db; continue; }
  pc = 0x1116d9d6; continue;
 }
 0x1116d9d6 => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.eax)), cpu.edx); }
  if cpu.zf { pc = 0x1116d9dd; continue; }
  pc = 0x1116d9db; continue;
 }
 0x1116d9db => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1116d9dd; continue;
 }
 0x1116d9dd => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116d9de(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116d9de); }
 let mut pc: u32 = 0x1116d9de;
 loop { match pc {
 0x1116d9de => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = 0x1000u32; cpu.eax = v; }
  cpu.push(0x1116d9eb); f_1116cab0(cpu);
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { cpu.sub32(cpu.ebx, cpu.r32(0x11188680u32)); }
  if !cpu.cf { pc = 0x1116db13; continue; }
  pc = 0x1116d9fe; continue;
 }
 0x1116d9fe => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 5u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx & 0x1fu32; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11188580u32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(8))), 0x1u8); }
  if cpu.zf { pc = 0x1116db13; continue; }
  pc = 0x1116da1a; continue;
 }
 0x1116da1a => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1116da23); f_1116b894(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x1116db1d; continue; }
  pc = 0x1116da32; continue;
 }
 0x1116da32 => {
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1116da3b); f_1116b894(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x1116db1d; continue; }
  pc = 0x1116da47; continue;
 }
 0x1116da47 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1116dac0; continue; }
  pc = 0x1116da51; continue;
 }
 0x1116da51 => {
  { let v = 0x1000u32; cpu.push(v); }
  { let v: u32 = 0xfffff000u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116da63); f_1116b760(cpu);
  { let v = 0x8000u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1116da6e); f_1116de6d(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116da74; continue;
 }
 0x1116da74 => {
  { let v: u32 = 0x1000u32; cpu.eax = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1116da7f; continue; }
  pc = 0x1116da7d; continue;
 }
 0x1116da7d => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x1116da7f; continue;
 }
 0x1116da7f => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffff000u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1116da8d); f_1116b92e(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x1116da9d; continue; }
  pc = 0x1116da95; continue;
 }
 0x1116da95 => {
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1116dab3; continue; }
  pc = 0x1116da9b; continue;
 }
 0x1116da9b => {
  pc = 0x1116da74; continue;
 }
 0x1116da9d => {
  { cpu.sub32(cpu.r32(0x11186d98u32), 0x5u32); }
  if !cpu.zf { pc = 0x1116dab0; continue; }
  pc = 0x1116daa6; continue;
 }
 0x1116daa6 => {
  { let v: u32 = 0xdu32; cpu.w32(0x11186d94u32, v); }
  pc = 0x1116dab0; continue;
 }
 0x1116dab0 => {
  { let v: u32 = cpu.esi | 0xffffffffu32; cpu.esi = v; }
  pc = 0x1116dab3; continue;
 }
 0x1116dab3 => {
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1116dabc); f_1116de6d(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1116db00; continue;
 }
 0x1116dac0 => {
  if (cpu.sf == cpu.of) { pc = 0x1116db00; continue; }
  pc = 0x1116dac2; continue;
 }
 0x1116dac2 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1116dacd); f_1116b894(cpu);
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1116dad3); f_1116bf41(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111750e8u32); cpu.push(0x1116dadd); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.neg32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.sbb32(cpu.esi, cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.neg32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0xffffffffu32); }
  if !cpu.zf { pc = 0x1116db00; continue; }
  pc = 0x1116daeb; continue;
 }
 0x1116daeb => {
  { let v: u32 = 0xdu32; cpu.w32(0x11186d94u32, v); }
  let t = cpu.r32(0x1117509cu32); cpu.push(0x1116dafb); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x11186d98u32, v); }
  pc = 0x1116db00; continue;
 }
 0x1116db00 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1116db0b); f_1116b894(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x1116db20; continue;
 }
 0x1116db13 => {
  { let v: u32 = 0x9u32; cpu.w32(0x11186d94u32, v); }
  pc = 0x1116db1d; continue;
 }
 0x1116db1d => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x1116db20; continue;
 }
 0x1116db20 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116db24(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116db24); }
 let mut pc: u32 = 0x1116db24;
 loop { match pc {
 0x1116db24 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x24u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u16 = cpu.r16(0xau32.wrapping_add(cpu.ebx)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = cpu.r16(0xau32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = 0x7fffu32; cpu.edx = v; }
  { let v: u32 = cpu.edi ^ cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.eax & cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.ecx & cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.edi & 0x8000u32; cpu.edi = v; }
  { cpu.sub16((cpu.eax as u16), 0x7fffu16); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  if !cpu.cf { pc = 0x1116dd24; continue; }
  pc = 0x1116db6c; continue;
 }
 0x1116db6c => {
  { cpu.sub16((cpu.ecx as u16), 0x7fffu16); }
  if !cpu.cf { pc = 0x1116dd24; continue; }
  pc = 0x1116db77; continue;
 }
 0x1116db77 => {
  { cpu.sub16((cpu.edx as u16), 0xbffdu16); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1116dd24; continue; }
  pc = 0x1116db82; continue;
 }
 0x1116db82 => {
  { cpu.sub16((cpu.edx as u16), 0x3fbfu16); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1116db8d; continue; }
  pc = 0x1116db89; continue;
 }
 0x1116db89 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1116dbc7; continue;
 }
 0x1116db8d => {
  { cpu.and16((cpu.eax as u16), (cpu.eax as u16)); }
  { let v: u32 = 0x7fffffffu32; cpu.edx = v; }
  if !cpu.zf { pc = 0x1116dbaf; continue; }
  pc = 0x1116db97; continue;
 }
 0x1116db97 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x8u32.wrapping_add(cpu.ebp))); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.r32(0x8u32.wrapping_add(cpu.esi)), cpu.edx); }
  if !cpu.zf { pc = 0x1116dbaf; continue; }
  pc = 0x1116db9f; continue;
 }
 0x1116db9f => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.esi)), cpu.eax); }
  if !cpu.zf { pc = 0x1116dbb1; continue; }
  pc = 0x1116dba6; continue;
 }
 0x1116dba6 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), cpu.eax); }
  if !cpu.zf { pc = 0x1116dbb1; continue; }
  pc = 0x1116dbaa; continue;
 }
 0x1116dbaa => {
  pc = 0x1116dd1e; continue;
 }
 0x1116dbaf => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x1116dbb1; continue;
 }
 0x1116dbb1 => {
  { cpu.sub16((cpu.ecx as u16), (cpu.eax as u16)); }
  if !cpu.zf { pc = 0x1116dbd4; continue; }
  pc = 0x1116dbb6; continue;
 }
 0x1116dbb6 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x8u32.wrapping_add(cpu.ebp))); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.r32(0x8u32.wrapping_add(cpu.ebx)), cpu.edx); }
  if !cpu.zf { pc = 0x1116dbd4; continue; }
  pc = 0x1116dbbe; continue;
 }
 0x1116dbbe => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.ebx)), cpu.eax); }
  if !cpu.zf { pc = 0x1116dbd4; continue; }
  pc = 0x1116dbc3; continue;
 }
 0x1116dbc3 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ebx)), cpu.eax); }
  if !cpu.zf { pc = 0x1116dbd4; continue; }
  pc = 0x1116dbc7; continue;
 }
 0x1116dbc7 => {
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x1116dd3f; continue;
 }
 0x1116dbd4 => {
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x5u32; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116dbe4; continue;
 }
 0x1116dbe4 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1116dc38; continue; }
  pc = 0x1116dbef; continue;
 }
 0x1116dbef => {
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebx); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116dc00; continue;
 }
 0x1116dc00 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r16(0x0u32.wrapping_add(cpu.eax)) as u32; cpu.eax = v; }
  { let v: u32 = cpu.r16(0x0u32.wrapping_add(cpu.ecx)) as u32; cpu.ecx = v; }
  { let v: u32 = cpu.imul2_32(cpu.eax, cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0xfffffffcu32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.push(v); }
  cpu.push(0x1116dc1e); f_1116d363(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1116dc2b; continue; }
  pc = 0x1116dc25; continue;
 }
 0x1116dc25 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u16 = cpu.inc16(cpu.r16(0x0u32.wrapping_add(cpu.eax))); cpu.w16(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1116dc2b; continue;
 }
 0x1116dc2b => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)).wrapping_add(0x2u32); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)).wrapping_sub(0x2u32); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.dec32(cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x1116dc00; continue; }
  pc = 0x1116dc38; continue;
 }
 0x1116dc38 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)).wrapping_add(0x2u32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.dec32(cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1116dbe4; continue; }
  pc = 0x1116dc48; continue;
 }
 0x1116dc48 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)).wrapping_add(0xc002u32); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub16(cpu.r16(0x8u32.wrapping_add(cpu.ebp)), 0x0u16); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1116dc7b; continue; }
  pc = 0x1116dc56; continue;
 }
 0x1116dc56 => {
  { cpu.and8(cpu.r8(0xffffffe7u32.wrapping_add(cpu.ebp)), 0x80u8); }
  if !cpu.zf { pc = 0x1116dc74; continue; }
  pc = 0x1116dc5c; continue;
 }
 0x1116dc5c => {
  { let v: u32 = 0xffffffdcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116dc65); f_1116d3e2(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)).wrapping_add(0xffffu32); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub16(cpu.r16(0x8u32.wrapping_add(cpu.ebp)), 0x0u16); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1116dc56; continue; }
  pc = 0x1116dc74; continue;
 }
 0x1116dc74 => {
  { cpu.sub16(cpu.r16(0x8u32.wrapping_add(cpu.ebp)), 0x0u16); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1116dcb4; continue; }
  pc = 0x1116dc7b; continue;
 }
 0x1116dc7b => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)).wrapping_add(0xffffu32); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub16(cpu.r16(0x8u32.wrapping_add(cpu.ebp)), 0x0u16); }
  if (cpu.sf == cpu.of) { pc = 0x1116dcb4; continue; }
  pc = 0x1116dc89; continue;
 }
 0x1116dc89 => {
  { let v: u32 = cpu.r16(0x8u32.wrapping_add(cpu.ebp)) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)).wrapping_add(cpu.eax); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x1116dc94; continue;
 }
 0x1116dc94 => {
  { cpu.and8(cpu.r8(0xffffffdcu32.wrapping_add(cpu.ebp)), 0x1u8); }
  if cpu.zf { pc = 0x1116dc9d; continue; }
  pc = 0x1116dc9a; continue;
 }
 0x1116dc9a => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116dc9d; continue;
 }
 0x1116dc9d => {
  { let v: u32 = 0xffffffdcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116dca6); f_1116d410(cpu);
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x1116dc94; continue; }
  pc = 0x1116dcaa; continue;
 }
 0x1116dcaa => {
  { cpu.sub32(cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x1116dcb4; continue; }
  pc = 0x1116dcb0; continue;
 }
 0x1116dcb0 => {
  { let v: u8 = cpu.r8(0xffffffdcu32.wrapping_add(cpu.ebp)) | 0x1u8; cpu.w8(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116dcb4; continue;
 }
 0x1116dcb4 => {
  { cpu.sub16(cpu.r16(0xffffffdcu32.wrapping_add(cpu.ebp)), 0x8000u16); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1116dccb; continue; }
  pc = 0x1116dcbc; continue;
 }
 0x1116dcbc => {
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x1ffffu32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x18000u32); }
  if !cpu.zf { pc = 0x1116dd00; continue; }
  pc = 0x1116dccb; continue;
 }
 0x1116dccb => {
  { cpu.sub32(cpu.r32(0xffffffdeu32.wrapping_add(cpu.ebp)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x1116dcfd; continue; }
  pc = 0x1116dcd1; continue;
 }
 0x1116dcd1 => {
  { let v: u32 = cpu.r32(0xffffffdeu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xffffffdeu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0xffffffe2u32.wrapping_add(cpu.ebp)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x1116dcf8; continue; }
  pc = 0x1116dcdb; continue;
 }
 0x1116dcdb => {
  { let v: u32 = cpu.r32(0xffffffe2u32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xffffffe2u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub16(cpu.r16(0xffffffe6u32.wrapping_add(cpu.ebp)), 0xffffu16); }
  if !cpu.zf { pc = 0x1116dcf2; continue; }
  pc = 0x1116dce7; continue;
 }
 0x1116dce7 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x8u32.wrapping_add(cpu.ebp))); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = 0x8000u16; cpu.w16(0xffffffe6u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116dd00; continue;
 }
 0x1116dcf2 => {
  { let v: u16 = cpu.inc16(cpu.r16(0xffffffe6u32.wrapping_add(cpu.ebp))); cpu.w16(0xffffffe6u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116dd00; continue;
 }
 0x1116dcf8 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffe2u32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffe2u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116dd00; continue;
 }
 0x1116dcfd => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffdeu32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffdeu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116dd00; continue;
 }
 0x1116dd00 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub16((cpu.eax as u16), 0x7fffu16); }
  if !cpu.cf { pc = 0x1116dd24; continue; }
  pc = 0x1116dd09; continue;
 }
 0x1116dd09 => {
  { let v: u16 = cpu.r16(0xffffffdeu32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.edi); cpu.eax = v; }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x2u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x6u32.wrapping_add(cpu.esi), v); }
  pc = 0x1116dd1e; continue;
 }
 0x1116dd1e => {
  { let v: u16 = (cpu.eax as u16); cpu.w16(0xau32.wrapping_add(cpu.esi), v); }
  pc = 0x1116dd3f; continue;
 }
 0x1116dd24 => {
  { let v: u16 = cpu.neg16((cpu.edi as u16)); cpu.edi = (cpu.edi & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.sbb32(cpu.edi, cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)) & 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edi & 0x80000000u32; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x7fff8000u32); cpu.edi = v; }
  { let v: u32 = cpu.and32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), 0x0u32); cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x1116dd3f; continue;
 }
 0x1116dd3f => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116dd44(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116dd44); }
 let mut pc: u32 = 0x1116dd44;
 loop { match pc {
 0x1116dd44 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x111849a8u32; cpu.ebx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.ebx.wrapping_sub(0x60u32); cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), cpu.ecx); }
  if cpu.zf { pc = 0x1116ddbd; continue; }
  pc = 0x1116dd5a; continue;
 }
 0x1116dd5a => {
  if (cpu.sf == cpu.of) { pc = 0x1116dd6c; continue; }
  pc = 0x1116dd5c; continue;
 }
 0x1116dd5c => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x11184b08u32; cpu.ebx = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx.wrapping_sub(0x60u32); cpu.ebx = v; }
  pc = 0x1116dd6c; continue;
 }
 0x1116dd6c => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), cpu.ecx); }
  if !cpu.zf { pc = 0x1116dd77; continue; }
  pc = 0x1116dd71; continue;
 }
 0x1116dd71 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1116dd77; continue;
 }
 0x1116dd77 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), cpu.ecx); }
  if cpu.zf { pc = 0x1116ddbd; continue; }
  pc = 0x1116dd7c; continue;
 }
 0x1116dd7c => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  pc = 0x1116dd7e; continue;
 }
 0x1116dd7e => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x54u32); cpu.ebx = v; }
  { let v: u32 = cpu.sar32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 3u32); cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax & 0x7u32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.zf { pc = 0x1116ddb6; continue; }
  pc = 0x1116dd8f; continue;
 }
 0x1116dd8f => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(4))), 0x8000u16); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.esi = v; }
  if cpu.cf { pc = 0x1116dda9; continue; }
  pc = 0x1116dd9d; continue;
 }
 0x1116dd9d => {
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { cpu.movs(4, false); }
  { cpu.movs(4, false); }
  { cpu.movs(4, false); }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff6u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff6u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.esi = v; }
  pc = 0x1116dda9; continue;
 }
 0x1116dda9 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1116ddb2); f_1116db24(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x1116ddb6; continue;
 }
 0x1116ddb6 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), cpu.ecx); }
  if !cpu.zf { pc = 0x1116dd7e; continue; }
  pc = 0x1116ddbb; continue;
 }
 0x1116ddbb => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x1116ddbd; continue;
 }
 0x1116ddbd => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116ddc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116ddc0); }
 let mut pc: u32 = 0x1116ddc0;
 loop { match pc {
 0x1116ddc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x1116ddcd; continue; }
  pc = 0x1116ddc9; continue;
 }
 0x1116ddc9 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116ddcd => {
  { let v = cpu.r32(0x1118731cu32); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0x11187544u32); cpu.push(v); }
  cpu.push(0x1116ddec); f_1116dee3(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x1cu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1116ddfa; continue; }
  pc = 0x1116ddf3; continue;
 }
 0x1116ddf3 => {
  { let v: u32 = 0x7fffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116ddfa => {
  { let v: u32 = cpu.add32(cpu.eax, 0xfffffffeu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116ddff(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116ddff); }
 let mut pc: u32 = 0x1116ddff;
 loop { match pc {
 0x1116ddff => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11186dc4u32); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x1116de60; continue; }
  pc = 0x1116de12; continue;
 }
 0x1116de12 => {
  { let v: u32 = cpu.r32(0x111750d0u32); cpu.ebx = v; }
  pc = 0x1116de18; continue;
 }
 0x1116de18 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x1116de24); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { cpu.sub32(cpu.ebp, cpu.edi); }
  if cpu.zf { pc = 0x1116de68; continue; }
  pc = 0x1116de2a; continue;
 }
 0x1116de2a => {
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x1116de30); f_111631dd(cpu);
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x1116de68; continue; }
  pc = 0x1116de39; continue;
 }
 0x1116de39 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x1116de46); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1116de68; continue; }
  pc = 0x1116de4a; continue;
 }
 0x1116de4a => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x1116de54); f_1116e18b(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x1116de18; continue; }
  pc = 0x1116de60; continue;
 }
 0x1116de60 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1116de62; continue;
 }
 0x1116de62 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116de68 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x1116de62; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116de6d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116de6d); }
 let mut pc: u32 = 0x1116de6d;
 loop { match pc {
 0x1116de6d => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.sub32(cpu.eax, cpu.r32(0x11188680u32)); }
  if !cpu.cf { pc = 0x1116ded4; continue; }
  pc = 0x1116de7a; continue;
 }
 0x1116de7a => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11188580u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(8))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), 0x1u8); }
  if cpu.zf { pc = 0x1116ded4; continue; }
  pc = 0x1116de96; continue;
 }
 0x1116de96 => {
  { let v: u8 = (cpu.ecx as u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = 0x8000u32; cpu.esi = v; }
  { let v: u32 = cpu.eax & 0x80u32; cpu.eax = v; }
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.esp)), cpu.esi); }
  if !cpu.zf { pc = 0x1116dead; continue; }
  pc = 0x1116dea8; continue;
 }
 0x1116dea8 => {
  { let v: u8 = (cpu.ecx as u8) & 0x7fu8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  pc = 0x1116deba; continue;
 }
 0x1116dead => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.esp)), 0x4000u32); }
  if !cpu.zf { pc = 0x1116dec8; continue; }
  pc = 0x1116deb7; continue;
 }
 0x1116deb7 => {
  { let v: u8 = (cpu.ecx as u8) | 0x80u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  pc = 0x1116deba; continue;
 }
 0x1116deba => {
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u16 = (cpu.eax as u16) & 0xc000u16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.add32(cpu.eax, cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116dec8 => {
  { let v: u32 = 0x16u32; cpu.w32(0x11186d94u32, v); }
  pc = 0x1116dede; continue;
 }
 0x1116ded4 => {
  { let v: u32 = 0x9u32; cpu.w32(0x11186d94u32, v); }
  pc = 0x1116dede; continue;
 }
 0x1116dede => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116dee3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116dee3); }
 let mut pc: u32 = 0x1116dee3;
 loop { match pc {
 0x1116dee3 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11178528u32; cpu.push(v); }
  { let v = 0x11169044u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x30u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0x11187094u32), cpu.ebx); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  if !cpu.zf { pc = 0x1116df56; continue; }
  pc = 0x1116df16; continue;
 }
 0x1116df16 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x111781b4u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x1117507cu32); cpu.push(0x1116df27); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1116df33; continue; }
  pc = 0x1116df2b; continue;
 }
 0x1116df2b => {
  { let v: u32 = cpu.edi; cpu.w32(0x11187094u32, v); }
  pc = 0x1116df56; continue;
 }
 0x1116df33 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x111781b0u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x111750ecu32); cpu.push(0x1116df44); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1116e14c; continue; }
  pc = 0x1116df4c; continue;
 }
 0x1116df4c => {
  { let v: u32 = 0x2u32; cpu.w32(0x11187094u32, v); }
  pc = 0x1116df56; continue;
 }
 0x1116df56 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1116df6d; continue; }
  pc = 0x1116df5d; continue;
 }
 0x1116df5d => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1116df66); f_1116e160(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116df6d; continue;
 }
 0x1116df6d => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.ebp)), cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1116df82; continue; }
  pc = 0x1116df72; continue;
 }
 0x1116df72 => {
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1116df7d); f_1116e160(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116df82; continue;
 }
 0x1116df82 => {
  { let v: u32 = cpu.r32(0x11187094u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x1116dfa7; continue; }
  pc = 0x1116df8c; continue;
 }
 0x1116df8c => {
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x111750ecu32); cpu.push(0x1116dfa2); cpu.call(t);
  pc = 0x1116e14e; continue;
 }
 0x1116dfa7 => {
  { cpu.sub32(cpu.eax, cpu.edi); }
  if !cpu.zf { pc = 0x1116e14c; continue; }
  pc = 0x1116dfaf; continue;
 }
 0x1116dfaf => {
  { cpu.sub32(cpu.r32(0x20u32.wrapping_add(cpu.ebp)), cpu.ebx); }
  if !cpu.zf { pc = 0x1116dfbc; continue; }
  pc = 0x1116dfb4; continue;
 }
 0x1116dfb4 => {
  { let v: u32 = cpu.r32(0x11186df8u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116dfbc; continue;
 }
 0x1116dfbc => {
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x1116dfc9; continue; }
  pc = 0x1116dfc0; continue;
 }
 0x1116dfc0 => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.ebp)), cpu.ebx); }
  if !cpu.zf { pc = 0x1116e061; continue; }
  pc = 0x1116dfc9; continue;
 }
 0x1116dfc9 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x1cu32.wrapping_add(cpu.ebp))); }
  if !cpu.zf { pc = 0x1116dfd6; continue; }
  pc = 0x1116dfce; continue;
 }
 0x1116dfce => {
  { let v = 0x2u32; cpu.push(v); }
  pc = 0x1116dfd0; continue;
 }
 0x1116dfd0 => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x1116e14e; continue;
 }
 0x1116dfd6 => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.ebp)), cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1116dfe2; continue; }
  pc = 0x1116dfdb; continue;
 }
 0x1116dfdb => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x1116e14e; continue;
 }
 0x1116dfe2 => {
  { cpu.sub32(cpu.esi, cpu.edi); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1116e027; continue; }
  pc = 0x1116dfe6; continue;
 }
 0x1116dfe6 => {
  { let v: u32 = 0xffffffc4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x1117513cu32); cpu.push(0x1116dff3); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1116e14c; continue; }
  pc = 0x1116dffb; continue;
 }
 0x1116dffb => {
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1116e02b; continue; }
  pc = 0x1116dfff; continue;
 }
 0x1116dfff => {
  { cpu.sub32(cpu.r32(0xffffffc4u32.wrapping_add(cpu.ebp)), 0x2u32); }
  if cpu.cf { pc = 0x1116e027; continue; }
  pc = 0x1116e005; continue;
 }
 0x1116e005 => {
  { let v: u32 = 0xffffffcau32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0xffffffcau32.wrapping_add(cpu.ebp)), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x1116e027; continue; }
  pc = 0x1116e00d; continue;
 }
 0x1116e00d => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x1116e027; continue; }
  pc = 0x1116e014; continue;
 }
 0x1116e014 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), cpu.r8(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.cf { pc = 0x1116e021; continue; }
  pc = 0x1116e01d; continue;
 }
 0x1116e01d => {
  { cpu.sub8((cpu.ecx as u8), (cpu.edx as u8)); }
  if (cpu.cf || cpu.zf) { pc = 0x1116dfce; continue; }
  pc = 0x1116e021; continue;
 }
 0x1116e021 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x1116e00d; continue; }
  pc = 0x1116e027; continue;
 }
 0x1116e027 => {
  { let v = 0x3u32; cpu.push(v); }
  pc = 0x1116dfd0; continue;
 }
 0x1116e02b => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.ebp)), cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1116e061; continue; }
  pc = 0x1116e030; continue;
 }
 0x1116e030 => {
  { cpu.sub32(cpu.r32(0xffffffc4u32.wrapping_add(cpu.ebp)), 0x2u32); }
  if cpu.cf { pc = 0x1116dfdb; continue; }
  pc = 0x1116e036; continue;
 }
 0x1116e036 => {
  { let v: u32 = 0xffffffcau32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0xffffffcau32.wrapping_add(cpu.ebp)), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x1116dfdb; continue; }
  pc = 0x1116e03e; continue;
 }
 0x1116e03e => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x1116dfdb; continue; }
  pc = 0x1116e045; continue;
 }
 0x1116e045 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), cpu.r8(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.cf { pc = 0x1116e056; continue; }
  pc = 0x1116e04e; continue;
 }
 0x1116e04e => {
  { cpu.sub8((cpu.ecx as u8), (cpu.edx as u8)); }
  if (cpu.cf || cpu.zf) { pc = 0x1116dfce; continue; }
  pc = 0x1116e056; continue;
 }
 0x1116e056 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x1116e03e; continue; }
  pc = 0x1116e05c; continue;
 }
 0x1116e05c => {
  pc = 0x1116dfdb; continue;
 }
 0x1116e061 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x9u32; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x111750d4u32); cpu.push(0x1116e072); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x1116e14c; continue; }
  pc = 0x1116e07d; continue;
 }
 0x1116e07d => {
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax.wrapping_add(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x3u32); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) & 0xfcu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.push(0x1116e08c); f_1116cab0(cpu);
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116e0b0; continue;
 }
 0x1116e0b0 => {
  { cpu.sub32(cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)), cpu.ebx); }
  if cpu.zf { pc = 0x1116e14c; continue; }
  pc = 0x1116e0b9; continue;
 }
 0x1116e0b9 => {
  { let v = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.r32(0x111750d4u32); cpu.esi = v; }
  let t = cpu.esi; cpu.push(0x1116e0cf); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1116e14c; continue; }
  pc = 0x1116e0d3; continue;
 }
 0x1116e0d3 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x9u32; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.esi; cpu.push(0x1116e0e2); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x1116e14c; continue; }
  pc = 0x1116e0eb; continue;
 }
 0x1116e0eb => {
  { let v: u32 = cpu.edi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x3u32); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) & 0xfcu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.push(0x1116e0fb); f_1116cab0(cpu);
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esp; cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116e11b; continue;
 }
 0x1116e11b => {
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x1116e14c; continue; }
  pc = 0x1116e11f; continue;
 }
 0x1116e11f => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x111750d4u32); cpu.push(0x1116e132); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1116e14c; continue; }
  pc = 0x1116e136; continue;
 }
 0x1116e136 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x1117507cu32); cpu.push(0x1116e14a); cpu.call(t);
  pc = 0x1116e14e; continue;
 }
 0x1116e14c => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1116e14e; continue;
 }
 0x1116e14e => {
  { let v: u32 = 0xffffffb4u32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116e09a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116e09a); }
 let mut pc: u32 = 0x1116e09a;
 loop { match pc {
 0x1116e09a => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116e09e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116e09e); }
 let mut pc: u32 = 0x1116e09e;
 loop { match pc {
 0x1116e09e => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.esp = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.sub32(cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)), cpu.ebx); }
  if cpu.zf { pc = 0x1116e14c; continue; }
  pc = 0x1116e0b9; continue;
 }
 0x1116e0b9 => {
  { let v = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.r32(0x111750d4u32); cpu.esi = v; }
  let t = cpu.esi; cpu.push(0x1116e0cf); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1116e14c; continue; }
  pc = 0x1116e0d3; continue;
 }
 0x1116e0d3 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x9u32; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.esi; cpu.push(0x1116e0e2); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x1116e14c; continue; }
  pc = 0x1116e0eb; continue;
 }
 0x1116e0eb => {
  { let v: u32 = cpu.edi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x3u32); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) & 0xfcu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.push(0x1116e0fb); f_1116cab0(cpu);
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esp; cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116e11b; continue;
 }
 0x1116e11b => {
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x1116e14c; continue; }
  pc = 0x1116e11f; continue;
 }
 0x1116e11f => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x111750d4u32); cpu.push(0x1116e132); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1116e14c; continue; }
  pc = 0x1116e136; continue;
 }
 0x1116e136 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x1117507cu32); cpu.push(0x1116e14a); cpu.call(t);
  pc = 0x1116e14e; continue;
 }
 0x1116e14c => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1116e14e; continue;
 }
 0x1116e14e => {
  { let v: u32 = 0xffffffb4u32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116e109(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116e109); }
 let mut pc: u32 = 0x1116e109;
 loop { match pc {
 0x1116e109 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116e10d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116e10d); }
 let mut pc: u32 = 0x1116e10d;
 loop { match pc {
 0x1116e10d => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.esp = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x1116e14c; continue; }
  pc = 0x1116e11f; continue;
 }
 0x1116e11f => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x111750d4u32); cpu.push(0x1116e132); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1116e14c; continue; }
  pc = 0x1116e136; continue;
 }
 0x1116e136 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x1117507cu32); cpu.push(0x1116e14a); cpu.call(t);
  pc = 0x1116e14e; continue;
 }
 0x1116e14c => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1116e14e; continue;
 }
 0x1116e14e => {
  { let v: u32 = 0xffffffb4u32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116e160(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116e160); }
 let mut pc: u32 = 0x1116e160;
 loop { match pc {
 0x1116e160 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.edx); cpu.ecx = v; }
  if cpu.zf { pc = 0x1116e17d; continue; }
  pc = 0x1116e170; continue;
 }
 0x1116e170 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); }
  if cpu.zf { pc = 0x1116e17d; continue; }
  pc = 0x1116e175; continue;
 }
 0x1116e175 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x1116e170; continue; }
  pc = 0x1116e17d; continue;
 }
 0x1116e17d => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  if !cpu.zf { pc = 0x1116e188; continue; }
  pc = 0x1116e183; continue;
 }
 0x1116e183 => {
  { let v: u32 = cpu.sub32(cpu.eax, cpu.r32(0x4u32.wrapping_add(cpu.esp))); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116e188 => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116e18b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116e18b); }
 let mut pc: u32 = 0x1116e18b;
 loop { match pc {
 0x1116e18b => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), cpu.edi); }
  if cpu.zf { pc = 0x1116e1ef; continue; }
  pc = 0x1116e19a; continue;
 }
 0x1116e19a => {
  { let v = 0x3du32; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1116e1a4); f_1116e3d1(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub32(cpu.esi, cpu.edi); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x1116e1ef; continue; }
  pc = 0x1116e1af; continue;
 }
 0x1116e1af => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), cpu.esi); }
  if cpu.zf { pc = 0x1116e1ef; continue; }
  pc = 0x1116e1b4; continue;
 }
 0x1116e1b4 => {
  { let v: u32 = cpu.r32(0x11186dbcu32); cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub8(cpu.r8(0x1u32.wrapping_add(cpu.esi)), (cpu.ebx as u8)); }
  { let v: u8 = (cpu.zf) as u8; cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { cpu.sub32(cpu.eax, cpu.r32(0x11186dc0u32)); }
  if !cpu.zf { pc = 0x1116e1d5; continue; }
  pc = 0x1116e1c9; continue;
 }
 0x1116e1c9 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116e1cf); f_1116e36a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x11186dbcu32, v); }
  pc = 0x1116e1d5; continue;
 }
 0x1116e1d5 => {
  { cpu.sub32(cpu.eax, cpu.edi); }
  if !cpu.zf { pc = 0x1116e22d; continue; }
  pc = 0x1116e1d9; continue;
 }
 0x1116e1d9 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), cpu.edi); }
  if cpu.zf { pc = 0x1116e1f7; continue; }
  pc = 0x1116e1de; continue;
 }
 0x1116e1de => {
  { cpu.sub32(cpu.r32(0x11186dc4u32), cpu.edi); }
  if cpu.zf { pc = 0x1116e1f7; continue; }
  pc = 0x1116e1e6; continue;
 }
 0x1116e1e6 => {
  cpu.push(0x1116e1eb); f_1116ddff(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1116e22d; continue; }
  pc = 0x1116e1ef; continue;
 }
 0x1116e1ef => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x1116e1f2; continue;
 }
 0x1116e1f2 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116e1f7 => {
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if !cpu.zf { pc = 0x1116e30b; continue; }
  pc = 0x1116e1ff; continue;
 }
 0x1116e1ff => {
  { let v = 0x4u32; cpu.push(v); }
  cpu.push(0x1116e206); f_111631dd(cpu);
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x11186dbcu32, v); }
  if cpu.zf { pc = 0x1116e1ef; continue; }
  pc = 0x1116e210; continue;
 }
 0x1116e210 => {
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { cpu.sub32(cpu.r32(0x11186dc4u32), cpu.edi); }
  if !cpu.zf { pc = 0x1116e22d; continue; }
  pc = 0x1116e21a; continue;
 }
 0x1116e21a => {
  { let v = 0x4u32; cpu.push(v); }
  cpu.push(0x1116e221); f_111631dd(cpu);
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x11186dc4u32, v); }
  if cpu.zf { pc = 0x1116e1ef; continue; }
  pc = 0x1116e22b; continue;
 }
 0x1116e22b => {
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1116e22d; continue;
 }
 0x1116e22d => {
  { let v: u32 = cpu.esi.wrapping_sub(cpu.r32(0x8u32.wrapping_add(cpu.ebp))); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x11186dbcu32); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1116e242); f_1116e312(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if (cpu.sf != cpu.of) { pc = 0x1116e28d; continue; }
  pc = 0x1116e24a; continue;
 }
 0x1116e24a => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edi)), 0x0u32); }
  if cpu.zf { pc = 0x1116e28d; continue; }
  pc = 0x1116e24f; continue;
 }
 0x1116e24f => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x1116e285; continue; }
  pc = 0x1116e253; continue;
 }
 0x1116e253 => {
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.edi = v; }
  cpu.push(0x1116e25e); f_11163251(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1116e25f; continue;
 }
 0x1116e25f => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edi)), 0x0u32); }
  if cpu.zf { pc = 0x1116e26f; continue; }
  pc = 0x1116e264; continue;
 }
 0x1116e264 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  pc = 0x1116e25f; continue;
 }
 0x1116e26f => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1116e27d); f_11163280(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x1116e2bf; continue; }
  pc = 0x1116e283; continue;
 }
 0x1116e283 => {
  pc = 0x1116e2ba; continue;
 }
 0x1116e285 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.esi.wrapping_mul(4)), v); }
  pc = 0x1116e2bf; continue;
 }
 0x1116e28d => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { pc = 0x1116e30b; continue; }
  pc = 0x1116e291; continue;
 }
 0x1116e291 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.sf == cpu.of) { pc = 0x1116e297; continue; }
  pc = 0x1116e295; continue;
 }
 0x1116e295 => {
  { let v: u32 = cpu.neg32(cpu.esi); cpu.esi = v; }
  pc = 0x1116e297; continue;
 }
 0x1116e297 => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.esi.wrapping_mul(4)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1116e2a5); f_11163280(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x1116e1ef; continue; }
  pc = 0x1116e2af; continue;
 }
 0x1116e2af => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))) & 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4)), v); }
  pc = 0x1116e2ba; continue;
 }
 0x1116e2ba => {
  { let v: u32 = cpu.eax; cpu.w32(0x11186dbcu32, v); }
  pc = 0x1116e2bf; continue;
 }
 0x1116e2bf => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x1116e30b; continue; }
  pc = 0x1116e2c5; continue;
 }
 0x1116e2c5 => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1116e2cd); f_11167410(cpu);
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116e2d5); f_111631dd(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x1116e30b; continue; }
  pc = 0x1116e2dd; continue;
 }
 0x1116e2dd => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1116e2e6); f_11167520(cpu);
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.r32(0x8u32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) & 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.sbb32(cpu.ebx, cpu.ebx); cpu.ebx = v; }
  { let v: u32 = !cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.ebx & cpu.eax; cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x11175078u32); cpu.push(0x1116e304); cpu.call(t);
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1116e30a); f_11163251(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1116e30b; continue;
 }
 0x1116e30b => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1116e1f2; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116e312(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116e312); }
 let mut pc: u32 = 0x1116e312;
 loop { match pc {
 0x1116e312 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11186dbcu32); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1116e34d; continue; }
  pc = 0x1116e320; continue;
 }
 0x1116e320 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  pc = 0x1116e324; continue;
 }
 0x1116e324 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x1116e32f); f_1116ddc0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1116e343; continue; }
  pc = 0x1116e336; continue;
 }
 0x1116e336 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edi.wrapping_mul(1))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0x3du8); }
  if cpu.zf { pc = 0x1116e35d; continue; }
  pc = 0x1116e33f; continue;
 }
 0x1116e33f => {
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x1116e35d; continue; }
  pc = 0x1116e343; continue;
 }
 0x1116e343 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1116e324; continue; }
  pc = 0x1116e34d; continue;
 }
 0x1116e34d => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.r32(0x11186dbcu32)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 2u32); cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  pc = 0x1116e35a; continue;
 }
 0x1116e35a => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116e35d => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.r32(0x11186dbcu32)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 2u32); cpu.eax = v; }
  pc = 0x1116e35a; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116e36a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116e36a); }
 let mut pc: u32 = 0x1116e36a;
 loop { match pc {
 0x1116e36a => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { pc = 0x1116e379; continue; }
  pc = 0x1116e375; continue;
 }
 0x1116e375 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116e379 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edi)), 0x0u32); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.edi); cpu.eax = v; }
  if cpu.zf { pc = 0x1116e38b; continue; }
  pc = 0x1116e381; continue;
 }
 0x1116e381 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x1116e381; continue; }
  pc = 0x1116e38b; continue;
 }
 0x1116e38b => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116e39b); f_111631dd(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = cpu.esi; cpu.ebp = v; }
  if !cpu.zf { pc = 0x1116e3ac; continue; }
  pc = 0x1116e3a4; continue;
 }
 0x1116e3a4 => {
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x1116e3ab); f_11163e5d(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1116e3ac; continue;
 }
 0x1116e3ac => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ebx = v; }
  pc = 0x1116e3b0; continue;
 }
 0x1116e3b0 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1116e3c7; continue; }
  pc = 0x1116e3b4; continue;
 }
 0x1116e3b4 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ebx.wrapping_add(0x4u32); cpu.ebx = v; }
  cpu.push(0x1116e3bd); f_1116e444(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  pc = 0x1116e3b0; continue;
 }
 0x1116e3c7 => {
  { let v: u32 = cpu.and32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), 0x0u32); cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116e3d1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116e3d1); }
 let mut pc: u32 = 0x1116e3d1;
 loop { match pc {
 0x1116e3d1 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { cpu.sub32(cpu.r32(0x1118732cu32), 0x0u32); }
  if !cpu.zf { pc = 0x1116e3ec; continue; }
  pc = 0x1116e3dd; continue;
 }
 0x1116e3dd => {
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1116e3e8); f_11161b00(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116e3ec => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  pc = 0x1116e3ef; continue;
 }
 0x1116e3ef => {
  { let v: u16 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)) as u16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.and16((cpu.eax as u16), (cpu.eax as u16)); }
  if cpu.zf { pc = 0x1116e432; continue; }
  pc = 0x1116e3f8; continue;
 }
 0x1116e3f8 => {
  { let v: u32 = (cpu.eax as u8) as u32; cpu.edx = v; }
  { cpu.and8(cpu.r8(0x11187441u32.wrapping_add(cpu.edx)), 0x4u8); }
  if cpu.zf { pc = 0x1116e41e; continue; }
  pc = 0x1116e404; continue;
 }
 0x1116e404 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.ecx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x1116e429; continue; }
  pc = 0x1116e40c; continue;
 }
 0x1116e40c => {
  { let v: u32 = (cpu.eax as u16) as u32; cpu.eax = v; }
  { let v: u32 = (cpu.edx as u8) as u32; cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 8u32); cpu.eax = v; }
  { let v: u32 = cpu.eax | cpu.edx; cpu.eax = v; }
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), cpu.eax); }
  if cpu.zf { pc = 0x1116e42d; continue; }
  pc = 0x1116e41c; continue;
 }
 0x1116e41c => {
  pc = 0x1116e426; continue;
 }
 0x1116e41e => {
  { let v: u32 = (cpu.eax as u16) as u32; cpu.edx = v; }
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), cpu.edx); }
  if cpu.zf { pc = 0x1116e432; continue; }
  pc = 0x1116e426; continue;
 }
 0x1116e426 => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  pc = 0x1116e3ef; continue;
 }
 0x1116e429 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116e42d => {
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116e432 => {
  { let v: u32 = (cpu.eax as u16) as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = !cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116e444(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116e444); }
 let mut pc: u32 = 0x1116e444;
 loop { match pc {
 0x1116e444 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1116e46b; continue; }
  pc = 0x1116e44d; continue;
 }
 0x1116e44d => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1116e453); f_11167410(cpu);
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116e45a); f_111631dd(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x1116e46b; continue; }
  pc = 0x1116e460; continue;
 }
 0x1116e460 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116e467); f_11167520(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116e46b => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116e470(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116e470); }
 let mut pc: u32 = 0x1116e470;
 loop { match pc {
 0x1116e470 => {
  { let v: u32 = 0x11174398u32; cpu.eax = v; }
  cpu.push(0x1116e47a); f_1116f6d0(cpu);
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), cpu.ebx); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  if cpu.zf { pc = 0x1116e4a5; continue; }
  pc = 0x1116e491; continue;
 }
 0x1116e491 => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = 0x11178548u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x1116e49f); f_1116e8c6(cpu);
  { let v: u32 = cpu.edi; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116e4a5; continue;
 }
 0x1116e4a5 => {
  { let v = 0x38u32; cpu.push(v); }
  cpu.push(0x1116e4ac); f_11161add(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  { let v: u32 = cpu.edi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x1116e4c0; continue; }
  pc = 0x1116e4b9; continue;
 }
 0x1116e4b9 => {
  cpu.push(0x1116e4be); f_1116eaf4(cpu);
  pc = 0x1116e4c2; continue;
 }
 0x1116e4c0 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1116e4c2; continue;
 }
 0x1116e4c2 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x1116e4ce); f_1116e6c4(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = 0x11178544u32; cpu.w32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x1cu32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116e4f6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116e4f6); }
 let mut pc: u32 = 0x1116e4f6;
 loop { match pc {
 0x1116e4f6 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ecx); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x1116e505); f_1116e521(cpu);
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x1116e50c); f_1116e914(cpu);
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.esp)), 0x1u8); }
  if cpu.zf { pc = 0x1116e51a; continue; }
  pc = 0x1116e513; continue;
 }
 0x1116e513 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1116e519); f_11162dd8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1116e51a; continue;
 }
 0x1116e51a => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116e521(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116e521); }
 let mut pc: u32 = 0x1116e521;
 loop { match pc {
 0x1116e521 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = 0x11178544u32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(1)), v); }
  f_1116e729(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116e534(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116e534); }
 let mut pc: u32 = 0x1116e534;
 loop { match pc {
 0x1116e534 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0x30u32.wrapping_add(cpu.ecx)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x1116e55e; continue; }
  pc = 0x1116e546; continue;
 }
 0x1116e546 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v: u8 = (cpu.eax as u8) | 0x2u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x1116e55a); f_1116e96c(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1116e56c; continue; }
  pc = 0x1116e55e; continue;
 }
 0x1116e55e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.r32(0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))), 0x2u32); cpu.w32(0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  pc = 0x1116e56c; continue;
 }
 0x1116e56c => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116e570(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116e570); }
 let mut pc: u32 = 0x1116e570;
 loop { match pc {
 0x1116e570 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = v; }
  cpu.push(0x1116e581); f_1116eb6f(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1116e589; continue; }
  pc = 0x1116e585; continue;
 }
 0x1116e585 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1116e594; continue;
 }
 0x1116e589 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.eax = v; }
  { let v: u8 = cpu.or8((cpu.eax as u8), 0x2u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x1116e594; continue;
 }
 0x1116e594 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ecx).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116e59f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116e59f); }
 let mut pc: u32 = 0x1116e59f;
 loop { match pc {
 0x1116e59f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x1116e5b6; continue; }
  pc = 0x1116e5ad; continue;
 }
 0x1116e5ad => {
  { let v: u32 = cpu.ecx | 0x2u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116e5b6 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1116e5c4; continue; }
  pc = 0x1116e5bd; continue;
 }
 0x1116e5bd => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x1116e5c4); f_1116e671(cpu);
  pc = 0x1116e5c4; continue;
 }
 0x1116e5c4 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116e5c8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116e5c8); }
 let mut pc: u32 = 0x1116e5c8;
 loop { match pc {
 0x1116e5c8 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))) & 0x0u32; cpu.w32(0x30u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { cpu.and8(cpu.r8(0x25u32.wrapping_add(cpu.eax)), 0x20u8); }
  if cpu.zf { pc = 0x1116e5fe; continue; }
  pc = 0x1116e5e2; continue;
 }
 0x1116e5e2 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x1116e5ec); cpu.call(t);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x1116e5fe; continue; }
  pc = 0x1116e5f1; continue;
 }
 0x1116e5f1 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = 0x6u32; cpu.w32(0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  pc = 0x1116e5fe; continue;
 }
 0x1116e5fe => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.and8(cpu.r8(0x25u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))), 0x40u8); }
  if cpu.zf { pc = 0x1116e646; continue; }
  pc = 0x1116e60a; continue;
 }
 0x1116e60a => {
  { let v = 0x11184548u32; cpu.push(v); }
  cpu.push(0x1116e614); f_111662f6(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x1116e628; continue; }
  pc = 0x1116e61a; continue;
 }
 0x1116e61a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))) | 0x2u32; cpu.w32(0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  pc = 0x1116e628; continue;
 }
 0x1116e628 => {
  { let v = 0x11184568u32; cpu.push(v); }
  cpu.push(0x1116e632); f_111662f6(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x1116e646; continue; }
  pc = 0x1116e638; continue;
 }
 0x1116e638 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.r32(0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))), 0x2u32); cpu.w32(0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  pc = 0x1116e646; continue;
 }
 0x1116e646 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116e648(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116e648); }
 let mut pc: u32 = 0x1116e648;
 loop { match pc {
 0x1116e648 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x1116e650); f_1116e59f(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1116e66b; continue; }
  pc = 0x1116e654; continue;
 }
 0x1116e654 => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = 0x11184f74u32; cpu.push(v); }
  cpu.push(0x1116e664); f_1116e738(cpu);
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x1116e66b); f_1116e5c8(cpu);
  pc = 0x1116e66b; continue;
 }
 0x1116e66b => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116e671(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116e671); }
 let mut pc: u32 = 0x1116e671;
 loop { match pc {
 0x1116e671 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.push(0x1116e682); cpu.call(t);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x1116e695; continue; }
  pc = 0x1116e687; continue;
 }
 0x1116e687 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.r32(0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))), 0x2u32); cpu.w32(0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  pc = 0x1116e695; continue;
 }
 0x1116e695 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116e699(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116e699); }
 let mut pc: u32 = 0x1116e699;
 loop { match pc {
 0x1116e699 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ecx); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x1116e6a8); f_1116e729(cpu);
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x1116e6af); f_1116e914(cpu);
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.esp)), 0x1u8); }
  if cpu.zf { pc = 0x1116e6bd; continue; }
  pc = 0x1116e6b6; continue;
 }
 0x1116e6b6 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1116e6bc); f_11162dd8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1116e6bd; continue;
 }
 0x1116e6bd => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116e6c4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116e6c4); }
 let mut pc: u32 = 0x1116e6c4;
 loop { match pc {
 0x1116e6c4 => {
  { let v: u32 = 0x111743beu32; cpu.eax = v; }
  cpu.push(0x1116e6ce); f_1116f6d0(cpu);
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x1116e6f9; continue; }
  pc = 0x1116e6e0; continue;
 }
 0x1116e6e0 => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = 0x11178558u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x1116e6ee); f_1116e8c6(cpu);
  { let v: u32 = 0x1u32; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116e6f9; continue;
 }
 0x1116e6f9 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = 0x11178554u32; cpu.w32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.esi); cpu.ecx = v; }
  cpu.push(0x1116e714); f_1116e93d(cpu);
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.r32(0x4u32.wrapping_add(cpu.esi)), 0x0u32); cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116e729(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116e729); }
 let mut pc: u32 = 0x1116e729;
 loop { match pc {
 0x1116e729 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = 0x11178554u32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(1)), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116e738(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116e738); }
 let mut pc: u32 = 0x1116e738;
 loop { match pc {
 0x1116e738 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1116e74a); f_11167410(cpu);
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  cpu.push(0x1116e754); f_11167410(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edi.wrapping_mul(1)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if (cpu.cf || cpu.zf) { pc = 0x1116e777; continue; }
  pc = 0x1116e76e; continue;
 }
 0x1116e76e => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edi); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116e77b; continue;
 }
 0x1116e777 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116e77b; continue;
 }
 0x1116e77b => {
  { cpu.and8(cpu.r8(0x24u32.wrapping_add(cpu.ecx)), 0xau8); }
  if !cpu.zf { pc = 0x1116e7c3; continue; }
  pc = 0x1116e781; continue;
 }
 0x1116e781 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1116e7c3; continue; }
  pc = 0x1116e78b; continue;
 }
 0x1116e78b => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.eax); cpu.ebx = v; }
  pc = 0x1116e791; continue;
 }
 0x1116e791 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.r8(0x2cu32.wrapping_add(cpu.eax)) as u32; cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  cpu.push(0x1116e7a5); f_1116e8a4(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x1116e7b8; continue; }
  pc = 0x1116e7aa; continue;
 }
 0x1116e7aa => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))) | 0x6u32; cpu.w32(0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  pc = 0x1116e7b8; continue;
 }
 0x1116e7b8 => {
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1116e791; continue; }
  pc = 0x1116e7c0; continue;
 }
 0x1116e7c0 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  pc = 0x1116e7c3; continue;
 }
 0x1116e7c3 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x1116e7eb; continue; }
  pc = 0x1116e7c7; continue;
 }
 0x1116e7c7 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  let t = cpu.r32(0x14u32.wrapping_add(cpu.eax)); cpu.push(0x1116e7d9); cpu.call(t);
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x1116e7eb; continue; }
  pc = 0x1116e7dd; continue;
 }
 0x1116e7dd => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))) | 0x6u32; cpu.w32(0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  pc = 0x1116e7eb; continue;
 }
 0x1116e7eb => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.and8(cpu.r8(0x24u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))), 0x8u8); }
  if cpu.zf { pc = 0x1116e834; continue; }
  pc = 0x1116e7f7; continue;
 }
 0x1116e7f7 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.edi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1116e834; continue; }
  pc = 0x1116e804; continue;
 }
 0x1116e804 => {
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x1116e805; continue;
 }
 0x1116e805 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.r8(0x2cu32.wrapping_add(cpu.eax)) as u32; cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  cpu.push(0x1116e819); f_1116e8a4(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x1116e82c; continue; }
  pc = 0x1116e81e; continue;
 }
 0x1116e81e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))) | 0x6u32; cpu.w32(0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  pc = 0x1116e82c; continue;
 }
 0x1116e82c => {
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1116e805; continue; }
  pc = 0x1116e834; continue;
 }
 0x1116e834 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  let t = cpu.r32(0x14u32.wrapping_add(cpu.eax)); cpu.push(0x1116e846); cpu.call(t);
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x1116e858; continue; }
  pc = 0x1116e84a; continue;
 }
 0x1116e84a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))) | 0x6u32; cpu.w32(0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  pc = 0x1116e858; continue;
 }
 0x1116e858 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.and8(cpu.r8(0x24u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))), 0x2u8); }
  if cpu.zf { pc = 0x1116e89b; continue; }
  pc = 0x1116e864; continue;
 }
 0x1116e864 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1116e89b; continue; }
  pc = 0x1116e86e; continue;
 }
 0x1116e86e => {
  { let v: u32 = 0x1u32.wrapping_add(cpu.eax); cpu.edi = v; }
  pc = 0x1116e871; continue;
 }
 0x1116e871 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.r8(0x2cu32.wrapping_add(cpu.eax)) as u32; cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  cpu.push(0x1116e885); f_1116e8a4(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x1116e898; continue; }
  pc = 0x1116e88a; continue;
 }
 0x1116e88a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.r32(0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))), 0x6u32); cpu.w32(0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  pc = 0x1116e898; continue;
 }
 0x1116e898 => {
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  if !cpu.zf { pc = 0x1116e871; continue; }
  pc = 0x1116e89b; continue;
 }
 0x1116e89b => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116e8a4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116e8a4); }
 let mut pc: u32 = 0x1116e8a4;
 loop { match pc {
 0x1116e8a4 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x20u32.wrapping_add(cpu.ecx))); }
  if !cpu.cf { pc = 0x1116e8ba; continue; }
  pc = 0x1116e8ac; continue;
 }
 0x1116e8ac => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.esp)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0x1cu32.wrapping_add(cpu.ecx))); cpu.w32(0x1cu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = (cpu.edx as u8) as u32; cpu.eax = v; }
  pc = 0x1116e8c3; continue;
 }
 0x1116e8ba => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.push(v); }
  let t = cpu.r32(0x1cu32.wrapping_add(cpu.eax)); cpu.push(0x1116e8c3); cpu.call(t);
  pc = 0x1116e8c3; continue;
 }
 0x1116e8c3 => {
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116e8c6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116e8c6); }
 let mut pc: u32 = 0x1116e8c6;
 loop { match pc {
 0x1116e8c6 => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.xor32(cpu.ecx, cpu.ecx); cpu.ecx = v; }
  { let v: u32 = 0x11178570u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x4u32; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x24u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x6u32; cpu.w32(0x28u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = 0x20u8; cpu.w8(0x2cu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x30u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.eax), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116e8f8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116e8f8); }
 let mut pc: u32 = 0x1116e8f8;
 loop { match pc {
 0x1116e8f8 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x1116e900); f_1116e914(cpu);
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.esp)), 0x1u8); }
  if cpu.zf { pc = 0x1116e90e; continue; }
  pc = 0x1116e907; continue;
 }
 0x1116e907 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1116e90d); f_11162dd8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1116e90e; continue;
 }
 0x1116e90e => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116e914(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116e914); }
 let mut pc: u32 = 0x1116e914;
 loop { match pc {
 0x1116e914 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.esi)), 0x0u32); }
  { let v: u32 = 0x11178570u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  if cpu.zf { pc = 0x1116e930; continue; }
  pc = 0x1116e923; continue;
 }
 0x1116e923 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x1116e930; continue; }
  pc = 0x1116e92a; continue;
 }
 0x1116e92a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(0x1116e930); cpu.call(t);
  pc = 0x1116e930; continue;
 }
 0x1116e930 => {
  { let v: u32 = cpu.and32(cpu.r32(0x4u32.wrapping_add(cpu.esi)), 0x0u32); cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x4u32; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116e93d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116e93d); }
 let mut pc: u32 = 0x1116e93d;
 loop { match pc {
 0x1116e93d => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.esi)), 0x0u32); }
  if cpu.zf { pc = 0x1116e953; continue; }
  pc = 0x1116e946; continue;
 }
 0x1116e946 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x1116e953; continue; }
  pc = 0x1116e94d; continue;
 }
 0x1116e94d => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(0x1116e953); cpu.call(t);
  pc = 0x1116e953; continue;
 }
 0x1116e953 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  if cpu.zf { pc = 0x1116e964; continue; }
  pc = 0x1116e95e; continue;
 }
 0x1116e95e => {
  { let v: u32 = cpu.and32(cpu.r32(0x8u32.wrapping_add(cpu.esi)), 0xfffffffbu32); cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x1116e968; continue;
 }
 0x1116e964 => {
  { let v: u32 = cpu.or32(cpu.r32(0x8u32.wrapping_add(cpu.esi)), 0x4u32); cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x1116e968; continue;
 }
 0x1116e968 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116e96c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116e96c); }
 let mut pc: u32 = 0x1116e96c;
 loop { match pc {
 0x1116e96c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.sub32(cpu.r32(0x30u32.wrapping_add(cpu.esi)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x1116eaa8; continue; }
  pc = 0x1116e97e; continue;
 }
 0x1116e97e => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0x4000u32; cpu.eax = v; }
  { let v: u8 = (cpu.edx as u8) & 0x80u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.neg8((cpu.edx as u8)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.sbb32(cpu.edx, cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx & cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.ebp)), 0x20u8); }
  if !cpu.zf { pc = 0x1116e99a; continue; }
  pc = 0x1116e997; continue;
 }
 0x1116e997 => {
  { let v: u8 = ((cpu.edx >> 8) as u8) | 0x1u8; cpu.edx = (cpu.edx & 0xffff00ff) | ((v as u32) << 8); }
  pc = 0x1116e99a; continue;
 }
 0x1116e99a => {
  { let v = 0x40u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.ebp)), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x1116e9a5; continue; }
  pc = 0x1116e9a2; continue;
 }
 0x1116e9a2 => {
  { let v: u8 = ((cpu.edx >> 8) as u8) | 0x4u8; cpu.edx = (cpu.edx & 0xffff00ff) | ((v as u32) << 8); }
  pc = 0x1116e9a5; continue;
 }
 0x1116e9a5 => {
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.ebp)), 0x8u8); }
  if cpu.zf { pc = 0x1116e9b2; continue; }
  pc = 0x1116e9ab; continue;
 }
 0x1116e9ab => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)) | 0x2u32; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx | 0x8u32; cpu.edx = v; }
  pc = 0x1116e9b2; continue;
 }
 0x1116e9b2 => {
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.ebp)), 0x10u8); }
  { let v: u32 = 0x200u32; cpu.edi = v; }
  if cpu.zf { pc = 0x1116e9c3; continue; }
  pc = 0x1116e9bd; continue;
 }
 0x1116e9bd => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)) | 0x2u32; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx | cpu.edi; cpu.edx = v; }
  pc = 0x1116e9c3; continue;
 }
 0x1116e9c3 => {
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.ebp)), 0x2u8); }
  if cpu.zf { pc = 0x1116e9e5; continue; }
  pc = 0x1116e9c9; continue;
 }
 0x1116e9c9 => {
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.ebp)), 0x1u8); }
  if cpu.zf { pc = 0x1116e9d4; continue; }
  pc = 0x1116e9cf; continue;
 }
 0x1116e9cf => {
  { let v: u32 = cpu.edx | 0x2u32; cpu.edx = v; }
  pc = 0x1116e9d7; continue;
 }
 0x1116e9d4 => {
  { let v: u32 = cpu.edx | 0x1u32; cpu.edx = v; }
  pc = 0x1116e9d7; continue;
 }
 0x1116e9d7 => {
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.ebp)), 0x4du8); }
  if !cpu.zf { pc = 0x1116e9ef; continue; }
  pc = 0x1116e9dd; continue;
 }
 0x1116e9dd => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)) | 0x10u32; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx | cpu.edi; cpu.edx = v; }
  pc = 0x1116e9ef; continue;
 }
 0x1116e9e5 => {
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.ebp)), 0x1u8); }
  if cpu.zf { pc = 0x1116eaa8; continue; }
  pc = 0x1116e9ef; continue;
 }
 0x1116e9ef => {
  { let v: u32 = cpu.r32(0x11178578u32); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx | cpu.r32(0x11178580u32); cpu.ebx = v; }
  { let v: u32 = cpu.ebx | cpu.r32(0x1117857cu32); cpu.ebx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, cpu.ebx); cpu.ecx = v; }
  if cpu.zf { pc = 0x1116ea37; continue; }
  pc = 0x1116ea08; continue;
 }
 0x1116ea08 => {
  { cpu.sub32(cpu.ecx, 0x800u32); }
  if cpu.zf { pc = 0x1116ea34; continue; }
  pc = 0x1116ea10; continue;
 }
 0x1116ea10 => {
  { cpu.sub32(cpu.ecx, 0xa00u32); }
  if cpu.zf { pc = 0x1116ea30; continue; }
  pc = 0x1116ea18; continue;
 }
 0x1116ea18 => {
  { cpu.sub32(cpu.ecx, 0xc00u32); }
  if cpu.zf { pc = 0x1116ea2c; continue; }
  pc = 0x1116ea20; continue;
 }
 0x1116ea20 => {
  { cpu.sub32(cpu.ecx, 0xe00u32); }
  if !cpu.zf { pc = 0x1116ea37; continue; }
  pc = 0x1116ea28; continue;
 }
 0x1116ea28 => {
  { let v = 0x40u32; cpu.push(v); }
  pc = 0x1116ea36; continue;
 }
 0x1116ea2c => {
  { let v = 0x30u32; cpu.push(v); }
  pc = 0x1116ea36; continue;
 }
 0x1116ea30 => {
  { let v = 0x20u32; cpu.push(v); }
  pc = 0x1116ea36; continue;
 }
 0x1116ea34 => {
  { let v = 0x10u32; cpu.push(v); }
  pc = 0x1116ea36; continue;
 }
 0x1116ea36 => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x1116ea37; continue;
 }
 0x1116ea37 => {
  { let v = 0x180u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1116ea46); f_1116bfd5(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.eax; cpu.w32(0x30u32.wrapping_add(cpu.esi), v); }
  if cpu.zf { pc = 0x1116eaa8; continue; }
  pc = 0x1116ea51; continue;
 }
 0x1116ea51 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x34u32.wrapping_add(cpu.esi), v); }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esi)), cpu.ebx); }
  if !cpu.zf { pc = 0x1116ea89; continue; }
  pc = 0x1116ea5f; continue;
 }
 0x1116ea5f => {
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.esi)), cpu.ebx); }
  if !cpu.zf { pc = 0x1116ea89; continue; }
  pc = 0x1116ea64; continue;
 }
 0x1116ea64 => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1116ea6a); f_11161add(cpu);
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x1116ea78; continue; }
  pc = 0x1116ea6f; continue;
 }
 0x1116ea6f => {
  { let v: u32 = 0x1u32; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x1116ea89; continue;
 }
 0x1116ea78 => {
  { let v: u32 = 0x200u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x1116ea89); f_1116f512(cpu);
  pc = 0x1116ea89; continue;
 }
 0x1116ea89 => {
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.ebp)), 0x4u8); }
  if cpu.zf { pc = 0x1116eab1; continue; }
  pc = 0x1116ea8f; continue;
 }
 0x1116ea8f => {
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.push(0x1116ea9c); cpu.call(t);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x1116eab1; continue; }
  pc = 0x1116eaa1; continue;
 }
 0x1116eaa1 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x1116eaa8); f_1116eb6f(cpu);
  pc = 0x1116eaa8; continue;
 }
 0x1116eaa8 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1116eaaa; continue;
 }
 0x1116eaaa => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 0x1116eab1 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x1116eaaa; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116eab5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116eab5); }
 let mut pc: u32 = 0x1116eab5;
 loop { match pc {
 0x1116eab5 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x11178584u32)); }
  if cpu.zf { pc = 0x1116eacd; continue; }
  pc = 0x1116eac5; continue;
 }
 0x1116eac5 => {
  { cpu.sub32(cpu.edi, cpu.r32(0x11178588u32)); }
  if !cpu.zf { pc = 0x1116eaec; continue; }
  pc = 0x1116eacd; continue;
 }
 0x1116eacd => {
  { cpu.sub32(cpu.r32(0x30u32.wrapping_add(cpu.esi)), 0xffffffffu32); }
  if cpu.zf { pc = 0x1116eaec; continue; }
  pc = 0x1116ead3; continue;
 }
 0x1116ead3 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.push(0x1116eada); cpu.call(t);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x1116eaec; continue; }
  pc = 0x1116eadf; continue;
 }
 0x1116eadf => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x30u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x1116eae8); f_1116de6d(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1116eaef; continue;
 }
 0x1116eaec => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x1116eaef; continue;
 }
 0x1116eaef => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116eaf4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116eaf4); }
 let mut pc: u32 = 0x1116eaf4;
 loop { match pc {
 0x1116eaf4 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x1116eafc); f_1116f322(cpu);
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esi)) & 0x0u32; cpu.w32(0x34u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.or32(cpu.r32(0x30u32.wrapping_add(cpu.esi)), 0xffffffffu32); cpu.w32(0x30u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x11178590u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116eb0e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116eb0e); }
 let mut pc: u32 = 0x1116eb0e;
 loop { match pc {
 0x1116eb0e => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x1116eb16); f_1116eb2a(cpu);
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.esp)), 0x1u8); }
  if cpu.zf { pc = 0x1116eb24; continue; }
  pc = 0x1116eb1d; continue;
 }
 0x1116eb1d => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1116eb23); f_11162dd8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1116eb24; continue;
 }
 0x1116eb24 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116eb2a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116eb2a); }
 let mut pc: u32 = 0x1116eb2a;
 loop { match pc {
 0x1116eb2a => {
  { let v: u32 = 0x111743d0u32; cpu.eax = v; }
  cpu.push(0x1116eb34); f_1116f6d0(cpu);
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x11178590u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0x34u32.wrapping_add(cpu.esi)), 0x0u32); }
  if cpu.zf { pc = 0x1116eb52; continue; }
  pc = 0x1116eb4b; continue;
 }
 0x1116eb4b => {
  cpu.push(0x1116eb50); f_1116eb6f(cpu);
  pc = 0x1116eb57; continue;
 }
 0x1116eb52 => {
  cpu.push(0x1116eb57); f_1116ecf5(cpu);
  pc = 0x1116eb57; continue;
 }
 0x1116eb57 => {
  { let v: u32 = cpu.or32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0xffffffffu32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x1116eb62); f_1116f36b(cpu);
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116eb6f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116eb6f); }
 let mut pc: u32 = 0x1116eb6f;
 loop { match pc {
 0x1116eb6f => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.sub32(cpu.r32(0x30u32.wrapping_add(cpu.esi)), 0xffffffffu32); }
  if cpu.zf { pc = 0x1116eb9b; continue; }
  pc = 0x1116eb79; continue;
 }
 0x1116eb79 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.push(0x1116eb7e); cpu.call(t);
  { let v = cpu.r32(0x30u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  cpu.push(0x1116eb88); f_11166218(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x1116eb9b; continue; }
  pc = 0x1116eb8e; continue;
 }
 0x1116eb8e => {
  { cpu.sub32(cpu.edi, 0xffffffffu32); }
  if cpu.zf { pc = 0x1116eb9b; continue; }
  pc = 0x1116eb93; continue;
 }
 0x1116eb93 => {
  { let v: u32 = cpu.or32(cpu.r32(0x30u32.wrapping_add(cpu.esi)), 0xffffffffu32); cpu.w32(0x30u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x1116eb9d; continue;
 }
 0x1116eb9b => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1116eb9d; continue;
 }
 0x1116eb9d => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116eba0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116eba0); }
 let mut pc: u32 = 0x1116eba0;
 loop { match pc {
 0x1116eba0 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x1116eba9); f_1116f4c7(cpu);
  { let v: u32 = cpu.edi | 0xffffffffu32; cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x1116ec0d; continue; }
  pc = 0x1116ebb0; continue;
 }
 0x1116ebb0 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x1116ebb7); f_1116ecf5(cpu);
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x1116ec0d; continue; }
  pc = 0x1116ebbb; continue;
 }
 0x1116ebbb => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x1116ebd1; continue; }
  pc = 0x1116ebc2; continue;
 }
 0x1116ebc2 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  pc = 0x1116ebd1; continue;
 }
 0x1116ebd1 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.esp)), cpu.edi); }
  if cpu.zf { pc = 0x1116ebee; continue; }
  pc = 0x1116ebd7; continue;
 }
 0x1116ebd7 => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x1116ebf6; continue; }
  pc = 0x1116ebdb; continue;
 }
 0x1116ebdb => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x20u32.wrapping_add(cpu.esi))); }
  if !cpu.cf { pc = 0x1116ebf6; continue; }
  pc = 0x1116ebe3; continue;
 }
 0x1116ebe3 => {
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x1116ebee); f_1116e8a4(cpu);
  pc = 0x1116ebee; continue;
 }
 0x1116ebee => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x1116ebf1; continue;
 }
 0x1116ebf1 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1116ebf6 => {
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x30u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x1116ec05); f_1116b92e(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if cpu.zf { pc = 0x1116ebee; continue; }
  pc = 0x1116ec0d; continue;
 }
 0x1116ec0d => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x1116ebf1; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116ec11(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116ec11); }
 let mut pc: u32 = 0x1116ec11;
 loop { match pc {
 0x1116ec11 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x1116ec1e); f_1116eca1(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1116ec2a; continue; }
  pc = 0x1116ec22; continue;
 }
 0x1116ec22 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) as u32; cpu.eax = v; }
  pc = 0x1116ec9d; continue;
 }
 0x1116ec2a => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x1116ec31); f_1116f4c7(cpu);
  { let v: u32 = cpu.edi | 0xffffffffu32; cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x1116ec85; continue; }
  pc = 0x1116ec38; continue;
 }
 0x1116ec38 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x1116ec3f); f_1116ecf5(cpu);
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x1116ec85; continue; }
  pc = 0x1116ec43; continue;
 }
 0x1116ec43 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esi)), 0x0u32); }
  if cpu.zf { pc = 0x1116ec64; continue; }
  pc = 0x1116ec49; continue;
 }
 0x1116ec49 => {
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x30u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x1116ec57); f_1116cadf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1116ec85; continue; }
  pc = 0x1116ec5e; continue;
 }
 0x1116ec5e => {
  { let v: u32 = cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  pc = 0x1116ec9d; continue;
 }
 0x1116ec64 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (cpu.cf || cpu.zf) { pc = 0x1116ec72; continue; }
  pc = 0x1116ec6e; continue;
 }
 0x1116ec6e => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ecx); cpu.eax = v; }
  pc = 0x1116ec74; continue;
 }
 0x1116ec72 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x1116ec74; continue;
 }
 0x1116ec74 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.r32(0x30u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x1116ec7e); f_1116cadf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1116ec89; continue; }
  pc = 0x1116ec85; continue;
 }
 0x1116ec85 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x1116ec9d; continue;
 }
 0x1116ec89 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.add32(cpu.eax, cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x24u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x28u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x2cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)) as u32; cpu.eax = v; }
  pc = 0x1116ec9d; continue;
 }
 0x1116ec9d => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116eca1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116eca1); }
 let mut pc: u32 = 0x1116eca1;
 loop { match pc {
 0x1116eca1 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if !cpu.cf { pc = 0x1116ecae; continue; }
  pc = 0x1116ecab; continue;
 }
 0x1116ecab => {
  { let v: u32 = cpu.sub32(cpu.eax, cpu.edx); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116ecae => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116ecb1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116ecb1); }
 let mut pc: u32 = 0x1116ecb1;
 loop { match pc {
 0x1116ecb1 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  if cpu.zf { pc = 0x1116eccc; continue; }
  pc = 0x1116ecbf; continue;
 }
 0x1116ecbf => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x1116ecc9; continue; }
  pc = 0x1116ecc2; continue;
 }
 0x1116ecc2 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x1116eced; continue; }
  pc = 0x1116ecc5; continue;
 }
 0x1116ecc5 => {
  { let v = 0x2u32; cpu.push(v); }
  pc = 0x1116eccb; continue;
 }
 0x1116ecc9 => {
  { let v = 0x1u32; cpu.push(v); }
  pc = 0x1116eccb; continue;
 }
 0x1116eccb => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x1116eccc; continue;
 }
 0x1116eccc => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x1116ecd3); f_1116ecf5(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x1116eced; continue; }
  pc = 0x1116ecd8; continue;
 }
 0x1116ecd8 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0x30u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x1116ece5); f_1116b894(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x1116ecf0; continue; }
  pc = 0x1116eced; continue;
 }
 0x1116eced => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x1116ecf0; continue;
 }
 0x1116ecf0 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116ecf5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116ecf5); }
 let mut pc: u32 = 0x1116ecf5;
 loop { match pc {
 0x1116ecf5 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.eax | 0xffffffffu32; cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if cpu.zf { pc = 0x1116edc9; continue; }
  pc = 0x1116ed08; continue;
 }
 0x1116ed08 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esi)), cpu.ebx); }
  if !cpu.zf { pc = 0x1116edc7; continue; }
  pc = 0x1116ed13; continue;
 }
 0x1116ed13 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if cpu.cf { pc = 0x1116ed21; continue; }
  pc = 0x1116ed1d; continue;
 }
 0x1116ed1d => {
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  pc = 0x1116ed23; continue;
 }
 0x1116ed21 => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x1116ed23; continue;
 }
 0x1116ed23 => {
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x1116ed56; continue; }
  pc = 0x1116ed27; continue;
 }
 0x1116ed27 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1116ed2f); f_1116b92e(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x1116ed56; continue; }
  pc = 0x1116ed36; continue;
 }
 0x1116ed36 => {
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1116edb3; continue; }
  pc = 0x1116ed3a; continue;
 }
 0x1116ed3a => {
  { cpu.sub32(cpu.r32(0x20u32.wrapping_add(cpu.esi)), cpu.ebx); }
  if cpu.zf { pc = 0x1116ed42; continue; }
  pc = 0x1116ed3f; continue;
 }
 0x1116ed3f => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi)).wrapping_sub(cpu.eax); cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  pc = 0x1116ed42; continue;
 }
 0x1116ed42 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1116ed51); f_11161c50(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1116edb3; continue;
 }
 0x1116ed56 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x1116ed66); f_1116eca1(cpu);
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1116edba; continue; }
  pc = 0x1116ed6a; continue;
 }
 0x1116ed6a => {
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx & 0x1fu32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x11188580u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(8))); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ebx as u8), 0x80u8); }
  if cpu.zf { pc = 0x1116eda0; continue; }
  pc = 0x1116ed87; continue;
 }
 0x1116ed87 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  pc = 0x1116ed8d; continue;
 }
 0x1116ed8d => {
  { cpu.sub32(cpu.ecx, cpu.edx); }
  if !cpu.cf { pc = 0x1116ed9a; continue; }
  pc = 0x1116ed91; continue;
 }
 0x1116ed91 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), 0xau8); }
  if !cpu.zf { pc = 0x1116ed97; continue; }
  pc = 0x1116ed96; continue;
 }
 0x1116ed96 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x1116ed97; continue;
 }
 0x1116ed97 => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  pc = 0x1116ed8d; continue;
 }
 0x1116ed9a => {
  { cpu.and8((cpu.ebx as u8), 0x2u8); }
  if cpu.zf { pc = 0x1116eda0; continue; }
  pc = 0x1116ed9f; continue;
 }
 0x1116ed9f => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x1116eda0; continue;
 }
 0x1116eda0 => {
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1116edab); f_1116b894(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x1116edb8; continue; }
  pc = 0x1116edb3; continue;
 }
 0x1116edb3 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x1116edc9; continue;
 }
 0x1116edb8 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x1116edba; continue;
 }
 0x1116edba => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)) | 0xffffffffu32; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x24u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x28u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x2cu32.wrapping_add(cpu.esi), v); }
  pc = 0x1116edc7; continue;
 }
 0x1116edc7 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1116edc9; continue;
 }
 0x1116edc9 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116edcd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116edcd); }
 let mut pc: u32 = 0x1116edcd;
 loop { match pc {
 0x1116edcd => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x30u32.wrapping_add(cpu.esi)), 0xffffffffu32); }
  if cpu.zf { pc = 0x1116ede0; continue; }
  pc = 0x1116edd6; continue;
 }
 0x1116edd6 => {
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.esi)), 0x0u32); }
  if cpu.zf { pc = 0x1116ede0; continue; }
  pc = 0x1116eddc; continue;
 }
 0x1116eddc => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1116ee08; continue;
 }
 0x1116ede0 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1116edff; continue; }
  pc = 0x1116ede8; continue;
 }
 0x1116ede8 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1116edff; continue; }
  pc = 0x1116edf0; continue;
 }
 0x1116edf0 => {
  { let v: u32 = cpu.add32(cpu.ecx, cpu.eax); cpu.ecx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x1116edfd); f_1116f512(cpu);
  pc = 0x1116ee06; continue;
 }
 0x1116edff => {
  { let v: u32 = 0x1u32; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x1116ee06; continue;
 }
 0x1116ee06 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x1116ee08; continue;
 }
 0x1116ee08 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116ee0c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116ee0c); }
 let mut pc: u32 = 0x1116ee0c;
 loop { match pc {
 0x1116ee0c => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ecx); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x1116ee1b); f_1116eead(cpu);
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x1116ee22); f_1116e914(cpu);
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.esp)), 0x1u8); }
  if cpu.zf { pc = 0x1116ee30; continue; }
  pc = 0x1116ee29; continue;
 }
 0x1116ee29 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1116ee2f); f_11162dd8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1116ee30; continue;
 }
 0x1116ee30 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116ee37(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116ee37); }
 let mut pc: u32 = 0x1116ee37;
 loop { match pc {
 0x1116ee37 => {
  { let v: u32 = 0x111743f6u32; cpu.eax = v; }
  cpu.push(0x1116ee41); f_1116f6d0(cpu);
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), cpu.edi); }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x1116ee6c; continue; }
  pc = 0x1116ee54; continue;
 }
 0x1116ee54 => {
  { let v: u32 = 0xcu32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = 0x111785c4u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x1116ee62); f_1116e8c6(cpu);
  { let v: u32 = 0x1u32; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116ee6c; continue;
 }
 0x1116ee6c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = 0x111785c0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.esi); cpu.ecx = v; }
  cpu.push(0x1116ee87); f_1116e93d(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.r32(0x24u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))), 0x1u32); cpu.w32(0x24u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x24u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116eead(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116eead); }
 let mut pc: u32 = 0x1116eead;
 loop { match pc {
 0x1116eead => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = 0x111785c0u32; cpu.w32(0xfffffff4u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(1)), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116eebc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116eebc); }
 let mut pc: u32 = 0x1116eebc;
 loop { match pc {
 0x1116eebc => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x1116eecc; continue; }
  pc = 0x1116eec8; continue;
 }
 0x1116eec8 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)) & 0x0u32; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x1116eecc; continue;
 }
 0x1116eecc => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x1116eee2; continue; }
  pc = 0x1116eeda; continue;
 }
 0x1116eeda => {
  { let v: u32 = cpu.ecx | 0x2u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  pc = 0x1116ef32; continue;
 }
 0x1116eee2 => {
  { cpu.sub32(cpu.r32(0x20u32.wrapping_add(cpu.eax)), 0x0u32); }
  if cpu.zf { pc = 0x1116ef06; continue; }
  pc = 0x1116eee8; continue;
 }
 0x1116eee8 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x1116eef8; continue; }
  pc = 0x1116eeec; continue;
 }
 0x1116eeec => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  cpu.push(0x1116eef4); f_1116eca1(cpu);
  { cpu.sub32(cpu.edi, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1116ef06; continue; }
  pc = 0x1116eef8; continue;
 }
 0x1116eef8 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = v; }
  cpu.push(0x1116ef06); f_1116e671(cpu);
  pc = 0x1116ef06; continue;
 }
 0x1116ef06 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { pc = 0x1116ef36; continue; }
  pc = 0x1116ef0a; continue;
 }
 0x1116ef0a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.and8(cpu.r8(0x24u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))), 0x1u8); }
  if cpu.zf { pc = 0x1116ef36; continue; }
  pc = 0x1116ef16; continue;
 }
 0x1116ef16 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x1116ef1d); f_1116f070(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = 0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1116ef36; continue; }
  pc = 0x1116ef2e; continue;
 }
 0x1116ef2e => {
  { let v: u8 = (cpu.eax as u8) | 0x2u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1116ef32; continue;
 }
 0x1116ef32 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1116ef39; continue;
 }
 0x1116ef36 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x1116ef39; continue;
 }
 0x1116ef39 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116ef3e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116ef3e); }
 let mut pc: u32 = 0x1116ef3e;
 loop { match pc {
 0x1116ef3e => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1116ef4f); f_1116eebc(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1116efea; continue; }
  pc = 0x1116ef57; continue;
 }
 0x1116ef57 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.edi = v; }
  { let v: u32 = 0x30u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), cpu.ebx); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if !cpu.zf { pc = 0x1116ef7c; continue; }
  pc = 0x1116ef6c; continue;
 }
 0x1116ef6c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.r32(0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))), 0x2u32); cpu.w32(0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  pc = 0x1116efea; continue;
 }
 0x1116ef7c => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.cf || cpu.zf) { pc = 0x1116ef6c; continue; }
  pc = 0x1116ef80; continue;
 }
 0x1116ef80 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = v; }
  cpu.push(0x1116ef8e); f_1116f672(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x1116efbf; continue; }
  pc = 0x1116ef96; continue;
 }
 0x1116ef96 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116ef9c); f_1116c49f(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x1116efdf; continue; }
  pc = 0x1116efa1; continue;
 }
 0x1116efa1 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.ecx.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = v; }
  cpu.push(0x1116efb8); f_1116f639(cpu);
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if cpu.cf { pc = 0x1116ef80; continue; }
  pc = 0x1116efbd; continue;
 }
 0x1116efbd => {
  pc = 0x1116efdf; continue;
 }
 0x1116efbf => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))) | 0x1u32; cpu.w32(0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  if !cpu.zf { pc = 0x1116efe3; continue; }
  pc = 0x1116efd1; continue;
 }
 0x1116efd1 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))) | 0x6u32; cpu.w32(0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  pc = 0x1116efdf; continue;
 }
 0x1116efdf => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x1116ef6c; continue; }
  pc = 0x1116efe3; continue;
 }
 0x1116efe3 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u8 = cpu.and8(cpu.r8(0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(1))), 0x0u8); cpu.w8(0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  pc = 0x1116efea; continue;
 }
 0x1116efea => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116eff3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116eff3); }
 let mut pc: u32 = 0x1116eff3;
 loop { match pc {
 0x1116eff3 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x1116effd); f_1116eebc(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1116f011; continue; }
  pc = 0x1116f001; continue;
 }
 0x1116f001 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = v; }
  cpu.push(0x1116f00f); f_1116f672(cpu);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116f011 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f016(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f016); }
 let mut pc: u32 = 0x1116f016;
 loop { match pc {
 0x1116f016 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.eax)), 0x0u32); }
  if !cpu.zf { pc = 0x1116f045; continue; }
  pc = 0x1116f026; continue;
 }
 0x1116f026 => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  cpu.push(0x1116f032); f_1116f04b(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x1116f045; continue; }
  pc = 0x1116f037; continue;
 }
 0x1116f037 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.r32(0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))), 0x2u32); cpu.w32(0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  pc = 0x1116f045; continue;
 }
 0x1116f045 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f04b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f04b); }
 let mut pc: u32 = 0x1116f04b;
 loop { match pc {
 0x1116f04b => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x24u32.wrapping_add(cpu.ecx)), cpu.eax); }
  if !cpu.cf { pc = 0x1116f062; continue; }
  pc = 0x1116f053; continue;
 }
 0x1116f053 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = (cpu.ecx as u8) as i8 as i32 as u32; cpu.eax = v; }
  pc = 0x1116f06d; continue;
 }
 0x1116f062 => {
  { let v: u32 = cpu.r8(0x4u32.wrapping_add(cpu.esp)) as i8 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x24u32.wrapping_add(cpu.eax)); cpu.push(0x1116f06d); cpu.call(t);
  pc = 0x1116f06d; continue;
 }
 0x1116f06d => {
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f070(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f070); }
 let mut pc: u32 = 0x1116f070;
 loop { match pc {
 0x1116f070 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = v; }
  cpu.push(0x1116f081); f_1116f672(cpu);
  pc = 0x1116f081; continue;
 }
 0x1116f081 => {
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x1116f0a1; continue; }
  pc = 0x1116f086; continue;
 }
 0x1116f086 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116f08c); f_1116c49f(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x1116f0af; continue; }
  pc = 0x1116f091; continue;
 }
 0x1116f091 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = v; }
  cpu.push(0x1116f09f); f_1116f5b6(cpu);
  pc = 0x1116f081; continue;
 }
 0x1116f0a1 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.r32(0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))), 0x1u32); cpu.w32(0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  pc = 0x1116f0af; continue;
 }
 0x1116f0af => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f0b1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f0b1); }
 let mut pc: u32 = 0x1116f0b1;
 loop { match pc {
 0x1116f0b1 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x1116f0bb); f_1116eebc(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1116f0e7; continue; }
  pc = 0x1116f0bf; continue;
 }
 0x1116f0bf => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = v; }
  cpu.push(0x1116f0cd); f_1116f602(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x1116f0e2; continue; }
  pc = 0x1116f0d2; continue;
 }
 0x1116f0d2 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.or32(cpu.r32(0x8u32.wrapping_add(cpu.ecx).wrapping_add(cpu.esi.wrapping_mul(1))), 0x1u32); cpu.w32(0x8u32.wrapping_add(cpu.ecx).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ecx).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116f0e2 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x8u32.wrapping_add(cpu.esi))); cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116f0e7 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f0ec(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f0ec); }
 let mut pc: u32 = 0x1116f0ec;
 loop { match pc {
 0x1116f0ec => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  cpu.push(0x1116f0fd); f_1116eebc(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1116f18b; continue; }
  pc = 0x1116f108; continue;
 }
 0x1116f108 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1116f188; continue; }
  pc = 0x1116f112; continue;
 }
 0x1116f112 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), cpu.edi); }
  if (cpu.cf || cpu.zf) { pc = 0x1116f185; continue; }
  pc = 0x1116f117; continue;
 }
 0x1116f117 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = v; }
  cpu.push(0x1116f125); f_1116f672(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x1116f14c; continue; }
  pc = 0x1116f12a; continue;
 }
 0x1116f12a => {
  { cpu.sub32(cpu.eax, cpu.r32(0x10u32.wrapping_add(cpu.ebp))); }
  if cpu.zf { pc = 0x1116f16e; continue; }
  pc = 0x1116f12f; continue;
 }
 0x1116f12f => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x1116f136; continue; }
  pc = 0x1116f133; continue;
 }
 0x1116f133 => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.ebx.wrapping_mul(1)), v); }
  pc = 0x1116f136; continue;
 }
 0x1116f136 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = v; }
  cpu.push(0x1116f144); f_1116f639(cpu);
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0xcu32.wrapping_add(cpu.ebp))); }
  if cpu.cf { pc = 0x1116f117; continue; }
  pc = 0x1116f14a; continue;
 }
 0x1116f14a => {
  pc = 0x1116f185; continue;
 }
 0x1116f14c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))) | 0x1u32; cpu.w32(0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  if !cpu.zf { pc = 0x1116f185; continue; }
  pc = 0x1116f15e; continue;
 }
 0x1116f15e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))) | 0x2u32; cpu.w32(0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  pc = 0x1116f185; continue;
 }
 0x1116f16e => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.esi)), 0x0u32); }
  if cpu.zf { pc = 0x1116f185; continue; }
  pc = 0x1116f174; continue;
 }
 0x1116f174 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x8u32.wrapping_add(cpu.esi))); cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = v; }
  cpu.push(0x1116f185); f_1116f639(cpu);
  pc = 0x1116f185; continue;
 }
 0x1116f185 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)).wrapping_add(cpu.edi); cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x1116f188; continue;
 }
 0x1116f188 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116f18b; continue;
 }
 0x1116f18b => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x1116f199; continue; }
  pc = 0x1116f18f; continue;
 }
 0x1116f18f => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x1116f199; continue; }
  pc = 0x1116f195; continue;
 }
 0x1116f195 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.ebx.wrapping_mul(1))) & 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.ebx.wrapping_mul(1)), v); }
  pc = 0x1116f199; continue;
 }
 0x1116f199 => {
  { let v: u32 = cpu.and32(cpu.r32(0x4u32.wrapping_add(cpu.esi)), 0x0u32); cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f1a6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f1a6); }
 let mut pc: u32 = 0x1116f1a6;
 loop { match pc {
 0x1116f1a6 => {
  { let v: u32 = 0x11174424u32; cpu.eax = v; }
  cpu.push(0x1116f1b0); f_1116f6d0(cpu);
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), cpu.ebx); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  if cpu.zf { pc = 0x1116f1db; continue; }
  pc = 0x1116f1c7; continue;
 }
 0x1116f1c7 => {
  { let v: u32 = 0xcu32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = 0x111785d4u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x1116f1d5); f_1116e8c6(cpu);
  { let v: u32 = cpu.edi; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116f1db; continue;
 }
 0x1116f1db => {
  { let v = 0x38u32; cpu.push(v); }
  cpu.push(0x1116f1e2); f_11161add(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  { let v: u32 = cpu.edi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x1116f1f6; continue; }
  pc = 0x1116f1ef; continue;
 }
 0x1116f1ef => {
  cpu.push(0x1116f1f4); f_1116eaf4(cpu);
  pc = 0x1116f1f8; continue;
 }
 0x1116f1f6 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1116f1f8; continue;
 }
 0x1116f1f8 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x1116f204); f_1116ee37(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = 0x111785d0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x1cu32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f22c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f22c); }
 let mut pc: u32 = 0x1116f22c;
 loop { match pc {
 0x1116f22c => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ecx); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x1116f23b); f_1116f257(cpu);
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x1116f242); f_1116e914(cpu);
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.esp)), 0x1u8); }
  if cpu.zf { pc = 0x1116f250; continue; }
  pc = 0x1116f249; continue;
 }
 0x1116f249 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1116f24f); f_11162dd8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1116f250; continue;
 }
 0x1116f250 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f257(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f257); }
 let mut pc: u32 = 0x1116f257;
 loop { match pc {
 0x1116f257 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = 0x111785d0u32; cpu.w32(0xfffffff4u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(1)), v); }
  f_1116eead(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f26a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f26a); }
 let mut pc: u32 = 0x1116f26a;
 loop { match pc {
 0x1116f26a => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0x30u32.wrapping_add(cpu.ecx)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x1116f294; continue; }
  pc = 0x1116f27c; continue;
 }
 0x1116f27c => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v: u8 = (cpu.eax as u8) | 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x1116f290); f_1116e96c(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1116f2a2; continue; }
  pc = 0x1116f294; continue;
 }
 0x1116f294 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.r32(0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))), 0x2u32); cpu.w32(0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  pc = 0x1116f2a2; continue;
 }
 0x1116f2a2 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f2a6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f2a6); }
 let mut pc: u32 = 0x1116f2a6;
 loop { match pc {
 0x1116f2a6 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x1116f2b1); f_1116e59f(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1116f31b; continue; }
  pc = 0x1116f2b5; continue;
 }
 0x1116f2b5 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x30u32.wrapping_add(cpu.eax)), 0x0u32); }
  if cpu.zf { pc = 0x1116f2df; continue; }
  pc = 0x1116f2c3; continue;
 }
 0x1116f2c3 => {
  { let v: u8 = cpu.r8(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.and8(cpu.r8(0xbu32.wrapping_add(cpu.ebp)), 0x0u8); cpu.w8(0xbu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xau32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xau32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11184f74u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x1116f2dd); f_1116e738(cpu);
  pc = 0x1116f313; continue;
 }
 0x1116f2df => {
  { let v: u32 = cpu.r8(0x8u32.wrapping_add(cpu.ebp)) as u32; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1116f2ec); f_1116e8a4(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x1116f313; continue; }
  pc = 0x1116f2f1; continue;
 }
 0x1116f2f1 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  let t = cpu.r32(0x1cu32.wrapping_add(cpu.eax)); cpu.push(0x1116f300); cpu.call(t);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x1116f313; continue; }
  pc = 0x1116f305; continue;
 }
 0x1116f305 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.r32(0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))), 0x6u32); cpu.w32(0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  pc = 0x1116f313; continue;
 }
 0x1116f313 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x1116f31a); f_1116e5c8(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x1116f31b; continue;
 }
 0x1116f31b => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f322(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f322); }
 let mut pc: u32 = 0x1116f322;
 loop { match pc {
 0x1116f322 => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.or32(cpu.r32(0xcu32.wrapping_add(cpu.eax)), 0xffffffffu32); cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x111785e0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x24u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x28u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x2cu32.wrapping_add(cpu.eax), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f34f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f34f); }
 let mut pc: u32 = 0x1116f34f;
 loop { match pc {
 0x1116f34f => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x1116f357); f_1116f36b(cpu);
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.esp)), 0x1u8); }
  if cpu.zf { pc = 0x1116f365; continue; }
  pc = 0x1116f35e; continue;
 }
 0x1116f35e => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1116f364); f_11162dd8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1116f365; continue;
 }
 0x1116f365 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f36b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f36b); }
 let mut pc: u32 = 0x1116f36b;
 loop { match pc {
 0x1116f36b => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = 0x111785e0u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x1116f379); f_1116f4b0(cpu);
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.esi)), 0x0u32); }
  if cpu.zf { pc = 0x1116f38d; continue; }
  pc = 0x1116f37f; continue;
 }
 0x1116f37f => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1116f38d; continue; }
  pc = 0x1116f386; continue;
 }
 0x1116f386 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1116f38c); f_11162dd8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1116f38d; continue;
 }
 0x1116f38d => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f38f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f38f); }
 let mut pc: u32 = 0x1116f38f;
 loop { match pc {
 0x1116f38f => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.eax)), 0x0u32); }
  if !cpu.zf { pc = 0x1116f3be; continue; }
  pc = 0x1116f397; continue;
 }
 0x1116f397 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x1116f3b5; continue; }
  pc = 0x1116f39f; continue;
 }
 0x1116f39f => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x1116f3b5; continue; }
  pc = 0x1116f3a7; continue;
 }
 0x1116f3a7 => {
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.edx); cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.r32(0x8u32.wrapping_add(cpu.eax)), 0x0u32); cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.eax), v); }
  pc = 0x1116f3c0; continue;
 }
 0x1116f3b5 => {
  { let v: u32 = 0x1u32; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  pc = 0x1116f3c0; continue;
 }
 0x1116f3be => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1116f3c0; continue;
 }
 0x1116f3c0 => {
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f3c3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f3c3); }
 let mut pc: u32 = 0x1116f3c3;
 loop { match pc {
 0x1116f3c3 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  if cpu.zf { pc = 0x1116f40f; continue; }
  pc = 0x1116f3da; continue;
 }
 0x1116f3da => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  pc = 0x1116f3dd; continue;
 }
 0x1116f3dd => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esi)), 0x0u32); }
  if !cpu.zf { pc = 0x1116f3f4; continue; }
  pc = 0x1116f3e3; continue;
 }
 0x1116f3e3 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x20u32.wrapping_add(cpu.esi))); }
  if !cpu.cf { pc = 0x1116f3f4; continue; }
  pc = 0x1116f3eb; continue;
 }
 0x1116f3eb => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0x1cu32.wrapping_add(cpu.esi))); cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  pc = 0x1116f404; continue;
 }
 0x1116f3f4 => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.edi)) as u32; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x1cu32.wrapping_add(cpu.eax)); cpu.push(0x1116f3ff); cpu.call(t);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x1116f40f; continue; }
  pc = 0x1116f404; continue;
 }
 0x1116f404 => {
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1116f3dd; continue; }
  pc = 0x1116f40f; continue;
 }
 0x1116f40f => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f419(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f419); }
 let mut pc: u32 = 0x1116f419;
 loop { match pc {
 0x1116f419 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esi)), 0x0u32); }
  if cpu.zf { pc = 0x1116f471; continue; }
  pc = 0x1116f42c; continue;
 }
 0x1116f42c => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.esi)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x1116f43a; continue; }
  pc = 0x1116f432; continue;
 }
 0x1116f432 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  let t = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.push(0x1116f437); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x1116f43a; continue;
 }
 0x1116f43a => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1116f467; continue; }
  pc = 0x1116f444; continue;
 }
 0x1116f444 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  pc = 0x1116f447; continue;
 }
 0x1116f447 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.esi)), 0xffffffffu32); }
  if cpu.zf { pc = 0x1116f467; continue; }
  pc = 0x1116f44d; continue;
 }
 0x1116f44d => {
  { let v: u8 = cpu.r8(0xcu32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  let t = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.push(0x1116f45d); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1116f447; continue; }
  pc = 0x1116f467; continue;
 }
 0x1116f467 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 0x1116f471 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  pc = 0x1116f474; continue;
 }
 0x1116f474 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x1116f467; continue; }
  pc = 0x1116f478; continue;
 }
 0x1116f478 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.push(0x1116f47f); cpu.call(t);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x1116f467; continue; }
  pc = 0x1116f484; continue;
 }
 0x1116f484 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if (cpu.sf != cpu.of) { pc = 0x1116f492; continue; }
  pc = 0x1116f490; continue;
 }
 0x1116f490 => {
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  pc = 0x1116f492; continue;
 }
 0x1116f492 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1116f474; continue; }
  pc = 0x1116f496; continue;
 }
 0x1116f496 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1116f4a0); f_11167610(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)).wrapping_add(cpu.edi); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)).wrapping_add(cpu.edi); cpu.w32(0x28u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)).wrapping_add(cpu.edi); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ebx.wrapping_sub(cpu.edi); cpu.ebx = v; }
  pc = 0x1116f474; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f4b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f4b0); }
 let mut pc: u32 = 0x1116f4b0;
 loop { match pc {
 0x1116f4b0 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x2cu32.wrapping_add(cpu.ecx))); }
  if cpu.cf { pc = 0x1116f4c3; continue; }
  pc = 0x1116f4b8; continue;
 }
 0x1116f4b8 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x18u32.wrapping_add(cpu.ecx))); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1116f4c3; continue; }
  pc = 0x1116f4c0; continue;
 }
 0x1116f4c0 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116f4c3 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f4c7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f4c7); }
 let mut pc: u32 = 0x1116f4c7;
 loop { match pc {
 0x1116f4c7 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ecx)), 0x0u32); }
  if !cpu.zf { pc = 0x1116f4e2; continue; }
  pc = 0x1116f4cd; continue;
 }
 0x1116f4cd => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ecx)), 0x0u32); }
  if !cpu.zf { pc = 0x1116f4e2; continue; }
  pc = 0x1116f4d3; continue;
 }
 0x1116f4d3 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  let t = cpu.r32(0x28u32.wrapping_add(cpu.eax)); cpu.push(0x1116f4d8); cpu.call(t);
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, 0x2u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116f4e2 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f4e5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f4e5); }
 let mut pc: u32 = 0x1116f4e5;
 loop { match pc {
 0x1116f4e5 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = 0x200u32; cpu.push(v); }
  cpu.push(0x1116f4f2); f_11161add(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x1116f4fc; continue; }
  pc = 0x1116f4f7; continue;
 }
 0x1116f4f7 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116f4fc => {
  { let v: u32 = 0x200u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x1116f50d); f_1116f512(cpu);
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f512(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f512); }
 let mut pc: u32 = 0x1116f512;
 loop { match pc {
 0x1116f512 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.esi)), 0x0u32); }
  if cpu.zf { pc = 0x1116f529; continue; }
  pc = 0x1116f51b; continue;
 }
 0x1116f51b => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1116f529; continue; }
  pc = 0x1116f522; continue;
 }
 0x1116f522 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116f528); f_11162dd8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1116f529; continue;
 }
 0x1116f529 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f542(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f542); }
 let mut pc: u32 = 0x1116f542;
 loop { match pc {
 0x1116f542 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f548(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f548); }
 let mut pc: u32 = 0x1116f548;
 loop { match pc {
 0x1116f548 => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  let t = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.push(0x1116f557); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f55a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f55a); }
 let mut pc: u32 = 0x1116f55a;
 loop { match pc {
 0x1116f55a => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x28u32.wrapping_add(cpu.esi))); }
  if !cpu.cf { pc = 0x1116f570; continue; }
  pc = 0x1116f565; continue;
 }
 0x1116f565 => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x1116f56e); f_1116f04b(cpu);
  pc = 0x1116f5b2; continue;
 }
 0x1116f570 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.push(0x1116f57d); cpu.call(t);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x1116f586; continue; }
  pc = 0x1116f582; continue;
 }
 0x1116f582 => {
  { let v: u32 = cpu.or32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1116f5b2; continue;
 }
 0x1116f586 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esi)), 0x0u32); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  if !cpu.zf { pc = 0x1116f5af; continue; }
  pc = 0x1116f591; continue;
 }
 0x1116f591 => {
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1116f5af; continue; }
  pc = 0x1116f598; continue;
 }
 0x1116f598 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1116f5a7); f_11161c50(cpu);
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1116f5af; continue;
 }
 0x1116f5af => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x1116f5b2; continue;
 }
 0x1116f5b2 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f5b6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f5b6); }
 let mut pc: u32 = 0x1116f5b6;
 loop { match pc {
 0x1116f5b6 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esi)), 0x0u32); }
  if cpu.zf { pc = 0x1116f5d6; continue; }
  pc = 0x1116f5bf; continue;
 }
 0x1116f5bf => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.esi)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x1116f5ca; continue; }
  pc = 0x1116f5c5; continue;
 }
 0x1116f5c5 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  let t = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.push(0x1116f5ca); cpu.call(t);
  pc = 0x1116f5ca; continue;
 }
 0x1116f5ca => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.push(0x1116f5d1); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116f5d6 => {
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1116f5e2; continue; }
  pc = 0x1116f5dd; continue;
 }
 0x1116f5dd => {
  { cpu.sub32(cpu.r32(0x28u32.wrapping_add(cpu.esi)), cpu.eax); }
  if cpu.cf { pc = 0x1116f5e9; continue; }
  pc = 0x1116f5e2; continue;
 }
 0x1116f5e2 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.push(0x1116f5e9); cpu.call(t);
  pc = 0x1116f5e9; continue;
 }
 0x1116f5e9 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x28u32.wrapping_add(cpu.esi))); cpu.w32(0x28u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x2cu32.wrapping_add(cpu.esi))); }
  if !cpu.cf { pc = 0x1116f5f9; continue; }
  pc = 0x1116f5f4; continue;
 }
 0x1116f5f4 => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) as u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116f5f9 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.push(0x1116f600); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f602(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f602); }
 let mut pc: u32 = 0x1116f602;
 loop { match pc {
 0x1116f602 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esi)), 0x0u32); }
  if cpu.zf { pc = 0x1116f620; continue; }
  pc = 0x1116f60b; continue;
 }
 0x1116f60b => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x1116f61a; continue; }
  pc = 0x1116f613; continue;
 }
 0x1116f613 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  let t = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.push(0x1116f618); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116f61a => {
  { let v: u32 = cpu.or32(cpu.r32(0xcu32.wrapping_add(cpu.esi)), 0xffffffffu32); cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116f620 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x2cu32.wrapping_add(cpu.esi))); }
  if !cpu.cf { pc = 0x1116f62d; continue; }
  pc = 0x1116f628; continue;
 }
 0x1116f628 => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) as u32; cpu.eax = v; }
  pc = 0x1116f634; continue;
 }
 0x1116f62d => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.push(0x1116f634); cpu.call(t);
  pc = 0x1116f634; continue;
 }
 0x1116f634 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x28u32.wrapping_add(cpu.esi))); cpu.w32(0x28u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f639(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f639); }
 let mut pc: u32 = 0x1116f639;
 loop { match pc {
 0x1116f639 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esi)), 0x0u32); }
  if cpu.zf { pc = 0x1116f655; continue; }
  pc = 0x1116f642; continue;
 }
 0x1116f642 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.esi)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x1116f64f; continue; }
  pc = 0x1116f648; continue;
 }
 0x1116f648 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  let t = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.push(0x1116f64d); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116f64f => {
  { let v: u32 = cpu.or32(cpu.r32(0xcu32.wrapping_add(cpu.esi)), 0xffffffffu32); cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116f655 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x2cu32.wrapping_add(cpu.esi))); }
  if cpu.cf { pc = 0x1116f664; continue; }
  pc = 0x1116f65d; continue;
 }
 0x1116f65d => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.push(0x1116f664); cpu.call(t);
  pc = 0x1116f664; continue;
 }
 0x1116f664 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x2cu32.wrapping_add(cpu.esi))); }
  if !cpu.cf { pc = 0x1116f670; continue; }
  pc = 0x1116f66c; continue;
 }
 0x1116f66c => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.esi), v); }
  pc = 0x1116f670; continue;
 }
 0x1116f670 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f672(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f672); }
 let mut pc: u32 = 0x1116f672;
 loop { match pc {
 0x1116f672 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esi)), 0x0u32); }
  if cpu.zf { pc = 0x1116f68e; continue; }
  pc = 0x1116f67b; continue;
 }
 0x1116f67b => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.esi)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x1116f689; continue; }
  pc = 0x1116f681; continue;
 }
 0x1116f681 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  let t = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.push(0x1116f686); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x1116f689; continue;
 }
 0x1116f689 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116f68e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.push(0x1116f695); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f698(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f698); }
 let mut pc: u32 = 0x1116f698;
 loop { match pc {
 0x1116f698 => {
  pc = cpu.r32(0x11175080u32); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f69e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f69e); }
 let mut pc: u32 = 0x1116f69e;
 loop { match pc {
 0x1116f69e => {
  { let v: u32 = 0x11178610u32; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x1116f6b2; continue; }
  pc = 0x1116f6ab; continue;
 }
 0x1116f6ab => {
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1116f6b1); f_11163251(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1116f6b2; continue;
 }
 0x1116f6b2 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f6b3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f6b3); }
 let mut pc: u32 = 0x1116f6b3;
 loop { match pc {
 0x1116f6b3 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x1116f6bb); f_1116f69e(cpu);
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.esp)), 0x1u8); }
  if cpu.zf { pc = 0x1116f6c9; continue; }
  pc = 0x1116f6c2; continue;
 }
 0x1116f6c2 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1116f6c8); f_11162dd8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1116f6c9; continue;
 }
 0x1116f6c9 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f6d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f6d0); }
 let mut pc: u32 = 0x1116f6d0;
 loop { match pc {
 0x1116f6d0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.ebp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f6f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f6f0); }
 let mut pc: u32 = 0x1116f6f0;
 loop { match pc {
 0x1116f6f0 => {
  { let v: u32 = 0xfffffc70u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffb34u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1116f703); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f707(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f707); }
 let mut pc: u32 = 0x1116f707;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116f707 => {
  { let v: u32 = 0x11178898u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f720(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f720); }
 let mut pc: u32 = 0x1116f720;
 loop { match pc {
 0x1116f720 => {
  { let v: u32 = 0xfffffb48u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f72b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f72b); }
 let mut pc: u32 = 0x1116f72b;
 loop { match pc {
 0x1116f72b => {
  { let v: u32 = 0xfffffb30u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f736(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f736); }
 let mut pc: u32 = 0x1116f736;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116f736 => {
  { let v: u32 = 0x111788c0u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f740(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f740); }
 let mut pc: u32 = 0x1116f740;
 loop { match pc {
 0x1116f740 => {
  { let v: u32 = 0xffffff00u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f74b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f74b); }
 let mut pc: u32 = 0x1116f74b;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116f74b => {
  { let v: u32 = 0x111788f0u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f760(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f760); }
 let mut pc: u32 = 0x1116f760;
 loop { match pc {
 0x1116f760 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x1cu32); cpu.ecx = v; }
  f_1101d430(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f76b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f76b); }
 let mut pc: u32 = 0x1116f76b;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116f76b => {
  { let v: u32 = 0x11178918u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f780(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f780); }
 let mut pc: u32 = 0x1116f780;
 loop { match pc {
 0x1116f780 => {
  { let v: u32 = 0xffffff98u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f788(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f788); }
 let mut pc: u32 = 0x1116f788;
 loop { match pc {
 0x1116f788 => {
  { let v: u32 = 0xffffffa4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f790(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f790); }
 let mut pc: u32 = 0x1116f790;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116f790 => {
  { let v: u32 = 0x11178940u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f7a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f7a0); }
 let mut pc: u32 = 0x1116f7a0;
 loop { match pc {
 0x1116f7a0 => {
  { let v: u32 = 0xffffff94u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11012240(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f7a8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f7a8); }
 let mut pc: u32 = 0x1116f7a8;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116f7a8 => {
  { let v: u32 = 0x11178970u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f7c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f7c0); }
 let mut pc: u32 = 0x1116f7c0;
 loop { match pc {
 0x1116f7c0 => {
  { let v: u32 = 0xfffffae0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1112c1d0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f7cb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f7cb); }
 let mut pc: u32 = 0x1116f7cb;
 loop { match pc {
 0x1116f7cb => {
  { let v: u32 = 0xfffffbe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1112c1d0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f7d6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f7d6); }
 let mut pc: u32 = 0x1116f7d6;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116f7d6 => {
  { let v: u32 = 0x11178998u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f7e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f7e0); }
 let mut pc: u32 = 0x1116f7e0;
 loop { match pc {
 0x1116f7e0 => {
  { let v: u32 = 0xfffffe64u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11012240(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f7eb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f7eb); }
 let mut pc: u32 = 0x1116f7eb;
 loop { match pc {
 0x1116f7eb => {
  { let v: u32 = 0xfffffe64u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11012240(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f7f6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f7f6); }
 let mut pc: u32 = 0x1116f7f6;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116f7f6 => {
  { let v: u32 = 0x111789c8u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f800(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f800); }
 let mut pc: u32 = 0x1116f800;
 loop { match pc {
 0x110149f0 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ecx); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110149fb); f_1116e521(cpu);
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x11014a02); f_1116e914(cpu);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116f800 => {
  { let v: u32 = 0xfffffdb8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x110149f0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f80b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f80b); }
 let mut pc: u32 = 0x1116f80b;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116f80b => {
  { let v: u32 = 0x111789f8u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f820(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f820); }
 let mut pc: u32 = 0x1116f820;
 loop { match pc {
 0x1116f820 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x4u32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f82b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f82b); }
 let mut pc: u32 = 0x1116f82b;
 loop { match pc {
 0x1116f82b => {
  { let v = 0x110ddc30u32; cpu.push(v); }
  { let v = 0x3u32; cpu.push(v); }
  { let v = 0xcu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0x44u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116f840); f_11162c62(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f841(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f841); }
 let mut pc: u32 = 0x1116f841;
 loop { match pc {
 0x1116f841 => {
  { let v = 0x110ddc30u32; cpu.push(v); }
  { let v = 0xcu32; cpu.push(v); }
  { let v = 0xcu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0x68u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116f856); f_11162c62(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f857(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f857); }
 let mut pc: u32 = 0x1116f857;
 loop { match pc {
 0x1116f857 => {
  { let v = 0x110ddc30u32; cpu.push(v); }
  { let v = 0x3u32; cpu.push(v); }
  { let v = 0xcu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0xf8u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116f86e); f_11162c62(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f86f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f86f); }
 let mut pc: u32 = 0x1116f86f;
 loop { match pc {
 0x1116f86f => {
  { let v = 0x110ddc30u32; cpu.push(v); }
  { let v = 0xcu32; cpu.push(v); }
  { let v = 0xcu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0x11cu32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116f886); f_11162c62(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f887(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f887); }
 let mut pc: u32 = 0x1116f887;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116f887 => {
  { let v: u32 = 0x11178a20u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f8a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f8a0); }
 let mut pc: u32 = 0x1116f8a0;
 loop { match pc {
 0x1116f8a0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x4u32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f8ab(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f8ab); }
 let mut pc: u32 = 0x1116f8ab;
 loop { match pc {
 0x1116f8ab => {
  { let v = 0x110ddc30u32; cpu.push(v); }
  { let v = 0x3u32; cpu.push(v); }
  { let v = 0xcu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0x44u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116f8c0); f_11162c62(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f8c1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f8c1); }
 let mut pc: u32 = 0x1116f8c1;
 loop { match pc {
 0x1116f8c1 => {
  { let v = 0x110ddc30u32; cpu.push(v); }
  { let v = 0xcu32; cpu.push(v); }
  { let v = 0xcu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0x68u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116f8d6); f_11162c62(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f8d7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f8d7); }
 let mut pc: u32 = 0x1116f8d7;
 loop { match pc {
 0x1116f8d7 => {
  { let v = 0x110ddc30u32; cpu.push(v); }
  { let v = 0x3u32; cpu.push(v); }
  { let v = 0xcu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0xf8u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116f8ee); f_11162c62(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f8ef(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f8ef); }
 let mut pc: u32 = 0x1116f8ef;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116f8ef => {
  { let v: u32 = 0x11178a68u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f900(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f900); }
 let mut pc: u32 = 0x1116f900;
 loop { match pc {
 0x1116f900 => {
  { let v: u32 = 0xfffffec4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_111604b0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f90b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f90b); }
 let mut pc: u32 = 0x1116f90b;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116f90b => {
  { let v: u32 = 0x11178aa8u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f920(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f920); }
 let mut pc: u32 = 0x1116f920;
 loop { match pc {
 0x1116f920 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1116f92d); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f931(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f931); }
 let mut pc: u32 = 0x1116f931;
 loop { match pc {
 0x1116f931 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1116f93e); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f942(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f942); }
 let mut pc: u32 = 0x1116f942;
 loop { match pc {
 0x1116f942 => {
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffb0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1116f94f); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f953(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f953); }
 let mut pc: u32 = 0x1116f953;
 loop { match pc {
 0x1116f953 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1116f960); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f964(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f964); }
 let mut pc: u32 = 0x1116f964;
 loop { match pc {
 0x1116f964 => {
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_110c5480(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f96c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f96c); }
 let mut pc: u32 = 0x1116f96c;
 loop { match pc {
 0x1116f96c => {
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x17au32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f97a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f97a); }
 let mut pc: u32 = 0x1116f97a;
 loop { match pc {
 0x1116f97a => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1116f987); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f98b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f98b); }
 let mut pc: u32 = 0x1116f98b;
 loop { match pc {
 0x1116f98b => {
  { let v: u32 = cpu.r32(0xffffffa8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1116f998); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f99c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f99c); }
 let mut pc: u32 = 0x1116f99c;
 loop { match pc {
 0x1116f99c => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101d590(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f9a4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f9a4); }
 let mut pc: u32 = 0x1116f9a4;
 loop { match pc {
 0x1116f9a4 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x604u32); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f9b2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f9b2); }
 let mut pc: u32 = 0x1116f9b2;
 loop { match pc {
 0x1116f9b2 => {
  { let v = 0x1101d430u32; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  { let v = 0x1eu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0x606u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116f9c9); f_11162c62(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f9ca(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f9ca); }
 let mut pc: u32 = 0x1116f9ca;
 loop { match pc {
 0x1101d920 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x1101d958; continue; }
  pc = 0x1101d92d; continue;
 }
 0x1101d92d => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11175030u32); cpu.edi = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x1101d937); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x1117505cu32); cpu.push(0x1101d93e); cpu.call(t);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x1101d944); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175054u32); cpu.push(0x1101d94b); cpu.call(t);
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1101d958 => {
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116f9ca => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x686u32); cpu.ecx = v; }
  pc = 0x1101d920; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f9d8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f9d8); }
 let mut pc: u32 = 0x1116f9d8;
 loop { match pc {
 0x1101d530 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x1101d568; continue; }
  pc = 0x1101d53d; continue;
 }
 0x1101d53d => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11175030u32); cpu.edi = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x1101d547); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x1117505cu32); cpu.push(0x1101d54e); cpu.call(t);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x1101d554); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175054u32); cpu.push(0x1101d55b); cpu.call(t);
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x14u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1101d568 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x14u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116f9d8 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x69eu32); cpu.ecx = v; }
  pc = 0x1101d530; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f9e6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f9e6); }
 let mut pc: u32 = 0x1116f9e6;
 loop { match pc {
 0x1116f9e6 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x6deu32); cpu.ecx = v; }
  f_11011e00(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116f9f4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116f9f4); }
 let mut pc: u32 = 0x1116f9f4;
 loop { match pc {
 0x1116f9f4 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x71au32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fa02(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fa02); }
 let mut pc: u32 = 0x1116fa02;
 loop { match pc {
 0x1116fa02 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x7c0u32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fa10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fa10); }
 let mut pc: u32 = 0x1116fa10;
 loop { match pc {
 0x1116fa10 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1116fa1d); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fa21(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fa21); }
 let mut pc: u32 = 0x1116fa21;
 loop { match pc {
 0x1116fa21 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1116fa2e); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fa32(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fa32); }
 let mut pc: u32 = 0x1116fa32;
 loop { match pc {
 0x1116fa32 => {
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101dec0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fa3a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fa3a); }
 let mut pc: u32 = 0x1116fa3a;
 loop { match pc {
 0x1116fa3a => {
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x202u32); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fa48(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fa48); }
 let mut pc: u32 = 0x1116fa48;
 loop { match pc {
 0x1116fa48 => {
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x204u32); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fa56(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fa56); }
 let mut pc: u32 = 0x1116fa56;
 loop { match pc {
 0x1116fa56 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1116fa63); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fa67(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fa67); }
 let mut pc: u32 = 0x1116fa67;
 loop { match pc {
 0x1116fa67 => {
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101e1f0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
