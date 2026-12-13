#![allow(warnings)]
use recomp_runtime::Cpu;
use super::*;

pub fn f_11173917(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173917); }
 let mut pc: u32 = 0x11173917;
 loop { match pc {
 0x11173917 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11173920); f_11162dd8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173922(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173922); }
 let mut pc: u32 = 0x11173922;
 loop { match pc {
 0x11173922 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1117392b); f_11162dd8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117392d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117392d); }
 let mut pc: u32 = 0x1117392d;
 loop { match pc {
 0x1117392d => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11173936); f_11162dd8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173938(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173938); }
 let mut pc: u32 = 0x11173938;
 loop { match pc {
 0x11173938 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11173941); f_11162dd8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173943(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173943); }
 let mut pc: u32 = 0x11173943;
 loop { match pc {
 0x11173943 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1117394c); f_11162dd8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117394e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117394e); }
 let mut pc: u32 = 0x1117394e;
 loop { match pc {
 0x1117394e => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11173957); f_11162dd8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173959(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173959); }
 let mut pc: u32 = 0x11173959;
 loop { match pc {
 0x11173959 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11173962); f_11162dd8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173964(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173964); }
 let mut pc: u32 = 0x11173964;
 loop { match pc {
 0x11173964 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1117396d); f_11162dd8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117396f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117396f); }
 let mut pc: u32 = 0x1117396f;
 loop { match pc {
 0x1117396f => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1112d100(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173977(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173977); }
 let mut pc: u32 = 0x11173977;
 loop { match pc {
 0x11173977 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11173980); f_11162dd8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173982(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173982); }
 let mut pc: u32 = 0x11173982;
 loop { match pc {
 0x11173982 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1117398b); f_11162dd8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117398d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117398d); }
 let mut pc: u32 = 0x1117398d;
 loop { match pc {
 0x1117398d => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11173996); f_11162dd8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173998(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173998); }
 let mut pc: u32 = 0x11173998;
 loop { match pc {
 0x11173998 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x111739a1); f_11162dd8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111739a3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111739a3); }
 let mut pc: u32 = 0x111739a3;
 loop { match pc {
 0x111739a3 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x111739ac); f_11162dd8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111739ae(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111739ae); }
 let mut pc: u32 = 0x111739ae;
 loop { match pc {
 0x111739ae => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x111739b7); f_11162dd8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111739b9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111739b9); }
 let mut pc: u32 = 0x111739b9;
 loop { match pc {
 0x111739b9 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x111739c2); f_11162dd8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111739c4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111739c4); }
 let mut pc: u32 = 0x111739c4;
 loop { match pc {
 0x111739c4 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x111739cd); f_11162dd8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111739cf(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111739cf); }
 let mut pc: u32 = 0x111739cf;
 loop { match pc {
 0x111739cf => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x111739d8); f_11162dd8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111739da(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111739da); }
 let mut pc: u32 = 0x111739da;
 loop { match pc {
 0x111739da => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x111739e3); f_11162dd8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111739e5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111739e5); }
 let mut pc: u32 = 0x111739e5;
 loop { match pc {
 0x111739e5 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x111739ee); f_11162dd8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111739f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111739f0); }
 let mut pc: u32 = 0x111739f0;
 loop { match pc {
 0x111739f0 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x111739f9); f_11162dd8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111739fb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111739fb); }
 let mut pc: u32 = 0x111739fb;
 loop { match pc {
 0x111739fb => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11173a04); f_11162dd8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173a06(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173a06); }
 let mut pc: u32 = 0x11173a06;
 loop { match pc {
 0x11173a06 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11173a0f); f_11162dd8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173a11(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173a11); }
 let mut pc: u32 = 0x11173a11;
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
 0x11173a11 => {
  { let v: u32 = 0x1117c880u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173a20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173a20); }
 let mut pc: u32 = 0x11173a20;
 loop { match pc {
 0x11173a20 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1112e270(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173a28(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173a28); }
 let mut pc: u32 = 0x11173a28;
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
 0x11173a28 => {
  { let v: u32 = 0x1117c980u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173a40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173a40); }
 let mut pc: u32 = 0x11173a40;
 loop { match pc {
 0x11173a40 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x4u32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173a4b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173a4b); }
 let mut pc: u32 = 0x11173a4b;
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
 0x11173a4b => {
  { let v: u32 = 0x1117c9a8u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173a60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173a60); }
 let mut pc: u32 = 0x11173a60;
 loop { match pc {
 0x11173a60 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_11130670(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173a68(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173a68); }
 let mut pc: u32 = 0x11173a68;
 loop { match pc {
 0x11173a68 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x9eu32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173a76(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173a76); }
 let mut pc: u32 = 0x11173a76;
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
 0x11173a76 => {
  { let v: u32 = 0x1117c9d0u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173a80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173a80); }
 let mut pc: u32 = 0x11173a80;
 loop { match pc {
 0x11173a80 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_11130670(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173a88(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173a88); }
 let mut pc: u32 = 0x11173a88;
 loop { match pc {
 0x11173a88 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x9eu32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173a96(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173a96); }
 let mut pc: u32 = 0x11173a96;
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
 0x11173a96 => {
  { let v: u32 = 0x1117ca00u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173aa0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173aa0); }
 let mut pc: u32 = 0x11173aa0;
 loop { match pc {
 0x11173aa0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_11135350(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173aa8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173aa8); }
 let mut pc: u32 = 0x11173aa8;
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
 0x11173aa8 => {
  { let v: u32 = 0x1117ca30u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173ac0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173ac0); }
 let mut pc: u32 = 0x11173ac0;
 loop { match pc {
 0x11173ac0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11173acd); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173ad1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173ad1); }
 let mut pc: u32 = 0x11173ad1;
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
 0x11173ad1 => {
  { let v: u32 = 0x1117ca58u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173ae0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173ae0); }
 let mut pc: u32 = 0x11173ae0;
 loop { match pc {
 0x11173ae0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_11134990(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173ae8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173ae8); }
 let mut pc: u32 = 0x11173ae8;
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
 0x11173ae8 => {
  { let v: u32 = 0x1117ca80u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173b00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173b00); }
 let mut pc: u32 = 0x11173b00;
 loop { match pc {
 0x11173b00 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11173b0d); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173b11(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173b11); }
 let mut pc: u32 = 0x11173b11;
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
 0x11173b11 => {
  { let v: u32 = 0x1117caa8u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173b20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173b20); }
 let mut pc: u32 = 0x11173b20;
 loop { match pc {
 0x11173b20 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_111320a0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173b28(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173b28); }
 let mut pc: u32 = 0x11173b28;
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
 0x11173b28 => {
  { let v: u32 = 0x1117cad0u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173b40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173b40); }
 let mut pc: u32 = 0x11173b40;
 loop { match pc {
 0x11173b40 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11173b49); f_11162dd8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173b4b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173b4b); }
 let mut pc: u32 = 0x11173b4b;
 loop { match pc {
 0x11173b4b => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11173b54); f_11162dd8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173b56(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173b56); }
 let mut pc: u32 = 0x11173b56;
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
 0x11173b56 => {
  { let v: u32 = 0x1117caf8u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173b60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173b60); }
 let mut pc: u32 = 0x11173b60;
 loop { match pc {
 0x11173b60 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11173b69); f_11162dd8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173b6b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173b6b); }
 let mut pc: u32 = 0x11173b6b;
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
 0x11173b6b => {
  { let v: u32 = 0x1117cb28u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173b80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173b80); }
 let mut pc: u32 = 0x11173b80;
 loop { match pc {
 0x11173b80 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_11132640(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173b88(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173b88); }
 let mut pc: u32 = 0x11173b88;
 loop { match pc {
 0x11173b88 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x78u32); cpu.ecx = v; }
  f_1112fe20(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173b93(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173b93); }
 let mut pc: u32 = 0x11173b93;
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
 0x11173b93 => {
  { let v: u32 = 0x1117cb50u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173ba0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173ba0); }
 let mut pc: u32 = 0x11173ba0;
 loop { match pc {
 0x11173ba0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_11132640(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173ba8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173ba8); }
 let mut pc: u32 = 0x11173ba8;
 loop { match pc {
 0x11173ba8 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x78u32); cpu.ecx = v; }
  f_1112fe20(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173bb3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173bb3); }
 let mut pc: u32 = 0x11173bb3;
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
 0x11173bb3 => {
  { let v: u32 = 0x1117cb80u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173bc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173bc0); }
 let mut pc: u32 = 0x11173bc0;
 loop { match pc {
 0x11173bc0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_111320a0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173bc8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173bc8); }
 let mut pc: u32 = 0x11173bc8;
 loop { match pc {
 0x11173bc8 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x60u32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173bd3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173bd3); }
 let mut pc: u32 = 0x11173bd3;
 loop { match pc {
 0x11173bd3 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x6cu32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173bde(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173bde); }
 let mut pc: u32 = 0x11173bde;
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
 0x11173bde => {
  { let v: u32 = 0x1117cbb0u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173bf0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173bf0); }
 let mut pc: u32 = 0x11173bf0;
 loop { match pc {
 0x11173bf0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_11134990(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173bf8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173bf8); }
 let mut pc: u32 = 0x11173bf8;
 loop { match pc {
 0x11173bf8 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x118u32); cpu.ecx = v; }
  f_11026de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173c06(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173c06); }
 let mut pc: u32 = 0x11173c06;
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
 0x11173c06 => {
  { let v: u32 = 0x1117cbe8u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173c10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173c10); }
 let mut pc: u32 = 0x11173c10;
 loop { match pc {
 0x11173c10 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_11134990(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173c18(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173c18); }
 let mut pc: u32 = 0x11173c18;
 loop { match pc {
 0x11173c18 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x118u32); cpu.ecx = v; }
  f_11026de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173c26(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173c26); }
 let mut pc: u32 = 0x11173c26;
 loop { match pc {
 0x11173c26 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x120u32); cpu.ecx = v; }
  f_11026de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173c34(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173c34); }
 let mut pc: u32 = 0x11173c34;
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
 0x11173c34 => {
  { let v: u32 = 0x1117cc18u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173c40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173c40); }
 let mut pc: u32 = 0x11173c40;
 loop { match pc {
 0x11173c40 => {
  { let v: u32 = 0xffffffd0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d430(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173c48(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173c48); }
 let mut pc: u32 = 0x11173c48;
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
 0x11173c48 => {
  { let v: u32 = 0x1117cc50u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173c60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173c60); }
 let mut pc: u32 = 0x11173c60;
 loop { match pc {
 0x11173c60 => {
  { let v: u32 = 0xffffffccu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d430(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173c68(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173c68); }
 let mut pc: u32 = 0x11173c68;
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
 0x11173c68 => {
  { let v: u32 = 0x1117cc78u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173c80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173c80); }
 let mut pc: u32 = 0x11173c80;
 loop { match pc {
 0x11173c80 => {
  { let v: u32 = 0xfffffe60u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1112c1d0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173c8b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173c8b); }
 let mut pc: u32 = 0x11173c8b;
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
 0x11173c8b => {
  { let v: u32 = 0x1117cca0u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173ca0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173ca0); }
 let mut pc: u32 = 0x11173ca0;
 loop { match pc {
 0x11173ca0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1112d100(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173ca8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173ca8); }
 let mut pc: u32 = 0x11173ca8;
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
 0x11173ca8 => {
  { let v: u32 = 0x1117ccc8u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173cc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173cc0); }
 let mut pc: u32 = 0x11173cc0;
 loop { match pc {
 0x11173cc0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1112d100(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173cc8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173cc8); }
 let mut pc: u32 = 0x11173cc8;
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
 0x11173cc8 => {
  { let v: u32 = 0x1117ccf0u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173ce0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173ce0); }
 let mut pc: u32 = 0x11173ce0;
 loop { match pc {
 0x11173ce0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1112d100(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173ce8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173ce8); }
 let mut pc: u32 = 0x11173ce8;
 loop { match pc {
 0x11173ce8 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x558u32); cpu.ecx = v; }
  f_111320a0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173cf6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173cf6); }
 let mut pc: u32 = 0x11173cf6;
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
 0x11173cf6 => {
  { let v: u32 = 0x1117cd18u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173d00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173d00); }
 let mut pc: u32 = 0x11173d00;
 loop { match pc {
 0x11173d00 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1112d100(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173d08(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173d08); }
 let mut pc: u32 = 0x11173d08;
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
 0x11173d08 => {
  { let v: u32 = 0x1117cd48u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173d20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173d20); }
 let mut pc: u32 = 0x11173d20;
 loop { match pc {
 0x11173d20 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1112e270(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173d28(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173d28); }
 let mut pc: u32 = 0x11173d28;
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
 0x11173d28 => {
  { let v: u32 = 0x1117cd70u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173d40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173d40); }
 let mut pc: u32 = 0x11173d40;
 loop { match pc {
 0x11173d40 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1112e270(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173d48(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173d48); }
 let mut pc: u32 = 0x11173d48;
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
 0x11173d48 => {
  { let v: u32 = 0x1117cd98u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173d60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173d60); }
 let mut pc: u32 = 0x11173d60;
 loop { match pc {
 0x11173d60 => {
  { let v: u32 = cpu.r32(0xfffffdf0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1112d100(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173d6b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173d6b); }
 let mut pc: u32 = 0x11173d6b;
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
 0x11173d6b => {
  { let v: u32 = 0x1117cdc0u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173d80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173d80); }
 let mut pc: u32 = 0x11173d80;
 loop { match pc {
 0x11173d80 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1112d100(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173d88(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173d88); }
 let mut pc: u32 = 0x11173d88;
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
 0x11173d88 => {
  { let v: u32 = 0x1117cde8u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173da0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173da0); }
 let mut pc: u32 = 0x11173da0;
 loop { match pc {
 0x11173da0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1112d100(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173da8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173da8); }
 let mut pc: u32 = 0x11173da8;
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
 0x11173da8 => {
  { let v: u32 = 0x1117ce10u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173dc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173dc0); }
 let mut pc: u32 = 0x11173dc0;
 loop { match pc {
 0x11173dc0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1112ef50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173dc8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173dc8); }
 let mut pc: u32 = 0x11173dc8;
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
 0x11173dc8 => {
  { let v: u32 = 0x1117ce38u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173de0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173de0); }
 let mut pc: u32 = 0x11173de0;
 loop { match pc {
 0x11173de0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1112ef50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173de8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173de8); }
 let mut pc: u32 = 0x11173de8;
 loop { match pc {
 0x11173de8 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1112e270(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173df0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173df0); }
 let mut pc: u32 = 0x11173df0;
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
 0x11173df0 => {
  { let v: u32 = 0x1117ce60u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173e00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173e00); }
 let mut pc: u32 = 0x11173e00;
 loop { match pc {
 0x111448f0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edi)), cpu.ebx); }
  if cpu.zf { pc = 0x11144966; continue; }
  pc = 0x111448fa; continue;
 }
 0x111448fa => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v = cpu.esi; cpu.push(v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1114493b; continue; }
  pc = 0x11144905; continue;
 }
 0x11144905 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.edx); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11144920; continue; }
  pc = 0x11144911; continue;
 }
 0x11144911 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11144917); f_11162dd8(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x11144920; continue;
 }
 0x11144920 => {
  { let v: u32 = 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x270fu32; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x10u32); cpu.ebx = v; }
  { cpu.sub32(cpu.ebp, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x11144905; continue; }
  pc = 0x11144939; continue;
 }
 0x11144939 => {
  { let v: u32 = cpu.xor32(cpu.ebx, cpu.ebx); cpu.ebx = v; }
  pc = 0x1114493b; continue;
 }
 0x1114493b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x11175030u32); cpu.esi = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x11144946); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x1117505cu32); cpu.push(0x1114494d); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x11144952); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175054u32); cpu.push(0x11144959); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11144966 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11173e00 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x11cu32); cpu.ecx = v; }
  pc = 0x111448f0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173e0e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173e0e); }
 let mut pc: u32 = 0x11173e0e;
 loop { match pc {
 0x11144a70 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edi)), cpu.ebp); }
  if cpu.zf { pc = 0x11144ae2; continue; }
  pc = 0x11144a7a; continue;
 }
 0x11144a7a => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  { let v = cpu.esi; cpu.push(v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11144ab7; continue; }
  pc = 0x11144a85; continue;
 }
 0x11144a85 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(8)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(8))); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if cpu.zf { pc = 0x11144a9c; continue; }
  pc = 0x11144a91; continue;
 }
 0x11144a91 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11144a97); f_11162dd8(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x11144a9c; continue;
 }
 0x11144a9c => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if cpu.zf { pc = 0x11144aaf; continue; }
  pc = 0x11144aa3; continue;
 }
 0x11144aa3 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11144aa9); f_11162dd8(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  pc = 0x11144aaf; continue;
 }
 0x11144aaf => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x11144a85; continue; }
  pc = 0x11144ab7; continue;
 }
 0x11144ab7 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11175030u32); cpu.esi = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x11144ac2); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x1117505cu32); cpu.push(0x11144ac9); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x11144ace); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175054u32); cpu.push(0x11144ad5); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x8u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11144ae2 => {
  { let v: u32 = cpu.ebp; cpu.w32(0x8u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11173e0e => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x128u32); cpu.ecx = v; }
  pc = 0x11144a70; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173e1c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173e1c); }
 let mut pc: u32 = 0x11173e1c;
 loop { match pc {
 0x11143ee0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11173e5cu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x11177ad8u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x1u32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0xe4u32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v: u32 = 0x4u32; cpu.ebx = v; }
  pc = 0x11143f19; continue;
 }
 0x11143f19 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if cpu.zf { pc = 0x11143f2c; continue; }
  pc = 0x11143f21; continue;
 }
 0x11143f21 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11143f27); f_11162dd8(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x11143f2c; continue;
 }
 0x11143f2c => {
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  if !cpu.zf { pc = 0x11143f19; continue; }
  pc = 0x11143f32; continue;
 }
 0x11143f32 => {
  { let v: u32 = cpu.r32(0x128u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x1cu32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if cpu.zf { pc = 0x11143fb4; continue; }
  pc = 0x11143f41; continue;
 }
 0x11143f41 => {
  { let v: u32 = cpu.r32(0x130u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11143f86; continue; }
  pc = 0x11143f4d; continue;
 }
 0x11143f4d => {
  { let v: u32 = cpu.r32(0x128u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(8)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(8))); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if cpu.zf { pc = 0x11143f68; continue; }
  pc = 0x11143f5d; continue;
 }
 0x11143f5d => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11143f63); f_11162dd8(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x11143f68; continue;
 }
 0x11143f68 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if cpu.zf { pc = 0x11143f7b; continue; }
  pc = 0x11143f6f; continue;
 }
 0x11143f6f => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11143f75); f_11162dd8(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  pc = 0x11143f7b; continue;
 }
 0x11143f7b => {
  { let v: u32 = cpu.r32(0x130u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x11143f4d; continue; }
  pc = 0x11143f86; continue;
 }
 0x11143f86 => {
  { let v: u32 = cpu.r32(0x128u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11175030u32); cpu.edi = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x11143f95); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x1117505cu32); cpu.push(0x11143f9c); cpu.call(t);
  { let v: u32 = cpu.r32(0x128u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x11143fa5); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175054u32); cpu.push(0x11143fac); cpu.call(t);
  { let v: u32 = cpu.ebp; cpu.w32(0x128u32.wrapping_add(cpu.esi), v); }
  pc = 0x11143fba; continue;
 }
 0x11143fb4 => {
  { let v: u32 = cpu.r32(0x11175030u32); cpu.edi = v; }
  pc = 0x11143fba; continue;
 }
 0x11143fba => {
  { let v: u32 = cpu.ebp; cpu.w32(0x130u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x12cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x11cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if cpu.zf { pc = 0x1114404d; continue; }
  pc = 0x11143fd8; continue;
 }
 0x11143fd8 => {
  { let v: u32 = cpu.r32(0x124u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11144027; continue; }
  pc = 0x11143fe4; continue;
 }
 0x11143fe4 => {
  { let v: u32 = cpu.r32(0x11cu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.ebp; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.edx); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11144003; continue; }
  pc = 0x11143ff4; continue;
 }
 0x11143ff4 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11143ffa); f_11162dd8(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x11144003; continue;
 }
 0x11144003 => {
  { let v: u32 = 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = 0x270fu32; cpu.w32(0x8u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x124u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.ebp.wrapping_add(0x10u32); cpu.ebp = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x11143fe4; continue; }
  pc = 0x1114401f; continue;
 }
 0x1114401f => {
  { let v: u32 = cpu.r32(0x11175030u32); cpu.edi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  pc = 0x11144027; continue;
 }
 0x11144027 => {
  { let v: u32 = cpu.r32(0x11cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x11144030); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x1117505cu32); cpu.push(0x11144037); cpu.call(t);
  { let v: u32 = cpu.r32(0x11cu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x11144040); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175054u32); cpu.push(0x11144047); cpu.call(t);
  { let v: u32 = cpu.ebp; cpu.w32(0x11cu32.wrapping_add(cpu.esi), v); }
  pc = 0x1114404d; continue;
 }
 0x1114404d => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x124u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x120u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11173e1c => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x4b4u32); cpu.ecx = v; }
  pc = 0x11143ee0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173e2a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173e2a); }
 let mut pc: u32 = 0x11173e2a;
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
 0x11173e2a => {
  { let v: u32 = 0x1117ce90u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173e40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173e40); }
 let mut pc: u32 = 0x11173e40;
 loop { match pc {
 0x111448f0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edi)), cpu.ebx); }
  if cpu.zf { pc = 0x11144966; continue; }
  pc = 0x111448fa; continue;
 }
 0x111448fa => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v = cpu.esi; cpu.push(v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1114493b; continue; }
  pc = 0x11144905; continue;
 }
 0x11144905 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.edx); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11144920; continue; }
  pc = 0x11144911; continue;
 }
 0x11144911 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11144917); f_11162dd8(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x11144920; continue;
 }
 0x11144920 => {
  { let v: u32 = 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x270fu32; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x10u32); cpu.ebx = v; }
  { cpu.sub32(cpu.ebp, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x11144905; continue; }
  pc = 0x11144939; continue;
 }
 0x11144939 => {
  { let v: u32 = cpu.xor32(cpu.ebx, cpu.ebx); cpu.ebx = v; }
  pc = 0x1114493b; continue;
 }
 0x1114493b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x11175030u32); cpu.esi = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x11144946); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x1117505cu32); cpu.push(0x1114494d); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x11144952); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175054u32); cpu.push(0x11144959); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11144966 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11173e40 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x11cu32); cpu.ecx = v; }
  pc = 0x111448f0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173e4e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173e4e); }
 let mut pc: u32 = 0x11173e4e;
 loop { match pc {
 0x11144a70 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edi)), cpu.ebp); }
  if cpu.zf { pc = 0x11144ae2; continue; }
  pc = 0x11144a7a; continue;
 }
 0x11144a7a => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  { let v = cpu.esi; cpu.push(v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11144ab7; continue; }
  pc = 0x11144a85; continue;
 }
 0x11144a85 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(8)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(8))); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if cpu.zf { pc = 0x11144a9c; continue; }
  pc = 0x11144a91; continue;
 }
 0x11144a91 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11144a97); f_11162dd8(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x11144a9c; continue;
 }
 0x11144a9c => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if cpu.zf { pc = 0x11144aaf; continue; }
  pc = 0x11144aa3; continue;
 }
 0x11144aa3 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11144aa9); f_11162dd8(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  pc = 0x11144aaf; continue;
 }
 0x11144aaf => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x11144a85; continue; }
  pc = 0x11144ab7; continue;
 }
 0x11144ab7 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11175030u32); cpu.esi = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x11144ac2); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x1117505cu32); cpu.push(0x11144ac9); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x11144ace); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175054u32); cpu.push(0x11144ad5); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x8u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11144ae2 => {
  { let v: u32 = cpu.ebp; cpu.w32(0x8u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11173e4e => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x128u32); cpu.ecx = v; }
  pc = 0x11144a70; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173e5c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173e5c); }
 let mut pc: u32 = 0x11173e5c;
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
 0x11173e5c => {
  { let v: u32 = 0x1117cec8u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173e70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173e70); }
 let mut pc: u32 = 0x11173e70;
 loop { match pc {
 0x111448f0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edi)), cpu.ebx); }
  if cpu.zf { pc = 0x11144966; continue; }
  pc = 0x111448fa; continue;
 }
 0x111448fa => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v = cpu.esi; cpu.push(v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1114493b; continue; }
  pc = 0x11144905; continue;
 }
 0x11144905 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.edx); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11144920; continue; }
  pc = 0x11144911; continue;
 }
 0x11144911 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11144917); f_11162dd8(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x11144920; continue;
 }
 0x11144920 => {
  { let v: u32 = 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x270fu32; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x10u32); cpu.ebx = v; }
  { cpu.sub32(cpu.ebp, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x11144905; continue; }
  pc = 0x11144939; continue;
 }
 0x11144939 => {
  { let v: u32 = cpu.xor32(cpu.ebx, cpu.ebx); cpu.ebx = v; }
  pc = 0x1114493b; continue;
 }
 0x1114493b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x11175030u32); cpu.esi = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x11144946); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x1117505cu32); cpu.push(0x1114494d); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x11144952); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175054u32); cpu.push(0x11144959); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11144966 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11173e70 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x11cu32); cpu.ecx = v; }
  pc = 0x111448f0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173e7e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173e7e); }
 let mut pc: u32 = 0x11173e7e;
 loop { match pc {
 0x11144a70 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edi)), cpu.ebp); }
  if cpu.zf { pc = 0x11144ae2; continue; }
  pc = 0x11144a7a; continue;
 }
 0x11144a7a => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  { let v = cpu.esi; cpu.push(v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11144ab7; continue; }
  pc = 0x11144a85; continue;
 }
 0x11144a85 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(8)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(8))); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if cpu.zf { pc = 0x11144a9c; continue; }
  pc = 0x11144a91; continue;
 }
 0x11144a91 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11144a97); f_11162dd8(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x11144a9c; continue;
 }
 0x11144a9c => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if cpu.zf { pc = 0x11144aaf; continue; }
  pc = 0x11144aa3; continue;
 }
 0x11144aa3 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11144aa9); f_11162dd8(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  pc = 0x11144aaf; continue;
 }
 0x11144aaf => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x11144a85; continue; }
  pc = 0x11144ab7; continue;
 }
 0x11144ab7 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11175030u32); cpu.esi = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x11144ac2); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x1117505cu32); cpu.push(0x11144ac9); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x11144ace); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175054u32); cpu.push(0x11144ad5); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x8u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11144ae2 => {
  { let v: u32 = cpu.ebp; cpu.w32(0x8u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11173e7e => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x128u32); cpu.ecx = v; }
  pc = 0x11144a70; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173e8c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173e8c); }
 let mut pc: u32 = 0x11173e8c;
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
 0x11173e8c => {
  { let v: u32 = 0x1117cef8u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173ea0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173ea0); }
 let mut pc: u32 = 0x11173ea0;
 loop { match pc {
 0x11173ea0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1112e270(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173ea8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173ea8); }
 let mut pc: u32 = 0x11173ea8;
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
 0x11173ea8 => {
  { let v: u32 = 0x1117cf28u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173ec0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173ec0); }
 let mut pc: u32 = 0x11173ec0;
 loop { match pc {
 0x11173ec0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1112e270(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173ec8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173ec8); }
 let mut pc: u32 = 0x11173ec8;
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
 0x11173ec8 => {
  { let v: u32 = 0x1117cf50u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173ee0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173ee0); }
 let mut pc: u32 = 0x11173ee0;
 loop { match pc {
 0x11173ee0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1112e270(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173ee8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173ee8); }
 let mut pc: u32 = 0x11173ee8;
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
 0x11173ee8 => {
  { let v: u32 = 0x1117cf78u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173f00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173f00); }
 let mut pc: u32 = 0x11173f00;
 loop { match pc {
 0x11173f00 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1112e270(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173f08(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173f08); }
 let mut pc: u32 = 0x11173f08;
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
 0x11173f08 => {
  { let v: u32 = 0x1117cfa0u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173f20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173f20); }
 let mut pc: u32 = 0x11173f20;
 loop { match pc {
 0x11173f20 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1112e270(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173f28(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173f28); }
 let mut pc: u32 = 0x11173f28;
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
 0x11173f28 => {
  { let v: u32 = 0x1117cfc8u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173f40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173f40); }
 let mut pc: u32 = 0x11173f40;
 loop { match pc {
 0x11173f40 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1112e270(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173f48(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173f48); }
 let mut pc: u32 = 0x11173f48;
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
 0x11173f48 => {
  { let v: u32 = 0x1117cff0u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173f60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173f60); }
 let mut pc: u32 = 0x11173f60;
 loop { match pc {
 0x11173f60 => {
  { let v: u32 = 0xfffffe64u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1112c1d0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173f6b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173f6b); }
 let mut pc: u32 = 0x11173f6b;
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
 0x11173f6b => {
  { let v: u32 = 0x1117d018u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173f80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173f80); }
 let mut pc: u32 = 0x11173f80;
 loop { match pc {
 0x11173f80 => {
  { let v: u32 = 0xffffff18u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffefcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11173f93); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173f97(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173f97); }
 let mut pc: u32 = 0x11173f97;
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
 0x11173f97 => {
  { let v: u32 = 0x1117d040u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173fb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173fb0); }
 let mut pc: u32 = 0x11173fb0;
 loop { match pc {
 0x11173fb0 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11056090(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173fb8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173fb8); }
 let mut pc: u32 = 0x11173fb8;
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
 0x11173fb8 => {
  { let v: u32 = 0x1117d068u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173fd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173fd0); }
 let mut pc: u32 = 0x11173fd0;
 loop { match pc {
 0x11173fd0 => {
  { let v: u32 = 0xffffffa8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11012240(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173fd8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173fd8); }
 let mut pc: u32 = 0x11173fd8;
 loop { match pc {
 0x11173fd8 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x4u32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173fe3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173fe3); }
 let mut pc: u32 = 0x11173fe3;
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
 0x11173fe3 => {
  { let v: u32 = 0x1117d090u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173ff0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173ff0); }
 let mut pc: u32 = 0x11173ff0;
 loop { match pc {
 0x11173ff0 => {
  { let v: u32 = 0xfffffc70u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffc34u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11174003); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11174007(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11174007); }
 let mut pc: u32 = 0x11174007;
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
 0x11174007 => {
  { let v: u32 = 0x1117d0c0u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11174020(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11174020); }
 let mut pc: u32 = 0x11174020;
 loop { match pc {
 0x11174020 => {
  { let v: u32 = 0xffffffe6u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11174028(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11174028); }
 let mut pc: u32 = 0x11174028;
 loop { match pc {
 0x11174028 => {
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11174030(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11174030); }
 let mut pc: u32 = 0x11174030;
 loop { match pc {
 0x11174030 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11174038(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11174038); }
 let mut pc: u32 = 0x11174038;
 loop { match pc {
 0x110a03a0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11171398u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  { let v: u32 = cpu.ebx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a03f4; continue; }
  pc = 0x110a03ce; continue;
 }
 0x110a03ce => {
  { cpu.sub32(cpu.r32(0x1acu32.wrapping_add(cpu.ecx)), cpu.ebx); }
  if cpu.zf { pc = 0x110a03f4; continue; }
  pc = 0x110a03d6; continue;
 }
 0x110a03d6 => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0xau32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0xbu32.wrapping_add(cpu.esi), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u16 = cpu.r16(0x8u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110a040a; continue; }
  pc = 0x110a03e9; continue;
 }
 0x110a03e9 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v: u32 = 0x78u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  pc = 0x110a0401; continue;
 }
 0x110a03f4 => {
  { let v: u16 = cpu.r16(0x8u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110a040a; continue; }
  pc = 0x110a03fd; continue;
 }
 0x110a03fd => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x78u32); cpu.ecx = v; }
  pc = 0x110a0401; continue;
 }
 0x110a0401 => {
  cpu.push(0x110a0406); f_1100ecc0(cpu);
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x110a040a; continue;
 }
 0x110a040a => {
  { let v: u16 = cpu.r16(0x8u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110a045c; continue; }
  pc = 0x110a0413; continue;
 }
 0x110a0413 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.edx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edx.wrapping_add(0x78u32); cpu.edx = v; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110a0457; continue; }
  pc = 0x110a0422; continue;
 }
 0x110a0422 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x110a0457; continue; }
  pc = 0x110a043e; continue;
 }
 0x110a043e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x110a044b; continue; }
  pc = 0x110a0444; continue;
 }
 0x110a0444 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xc8u32.wrapping_add(cpu.edi), v); }
  pc = 0x110a044b; continue;
 }
 0x110a044b => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.edx); cpu.ecx = v; }
  cpu.push(0x110a0457); f_11003d70(cpu);
  pc = 0x110a0457; continue;
 }
 0x110a0457 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x110a045c; continue;
 }
 0x110a045c => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x110a048a; continue; }
  pc = 0x110a0466; continue;
 }
 0x110a0466 => {
  { cpu.sub32(cpu.r32(0x1acu32.wrapping_add(cpu.ecx)), cpu.ebx); }
  if cpu.zf { pc = 0x110a048a; continue; }
  pc = 0x110a046e; continue;
 }
 0x110a046e => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x5u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x6u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110a04a0; continue; }
  pc = 0x110a0481; continue;
 }
 0x110a0481 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x110a0494; continue;
 }
 0x110a048a => {
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110a04a0; continue; }
  pc = 0x110a0493; continue;
 }
 0x110a0493 => {
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x110a0494; continue;
 }
 0x110a0494 => {
  { let v: u32 = cpu.ecx.wrapping_add(0x78u32); cpu.ecx = v; }
  cpu.push(0x110a049c); f_1100ecc0(cpu);
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x2u32.wrapping_add(cpu.esi), v); }
  pc = 0x110a04a0; continue;
 }
 0x110a04a0 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x110a04d1; continue; }
  pc = 0x110a04aa; continue;
 }
 0x110a04aa => {
  { cpu.sub32(cpu.r32(0x1acu32.wrapping_add(cpu.ecx)), cpu.ebx); }
  if cpu.zf { pc = 0x110a04d1; continue; }
  pc = 0x110a04b2; continue;
 }
 0x110a04b2 => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x5u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x6u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110a04e7; continue; }
  pc = 0x110a04c5; continue;
 }
 0x110a04c5 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x78u32.wrapping_add(cpu.edx); cpu.ecx = v; }
  pc = 0x110a04de; continue;
 }
 0x110a04d1 => {
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110a04e7; continue; }
  pc = 0x110a04da; continue;
 }
 0x110a04da => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x78u32); cpu.ecx = v; }
  pc = 0x110a04de; continue;
 }
 0x110a04de => {
  cpu.push(0x110a04e3); f_1100ecc0(cpu);
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x2u32.wrapping_add(cpu.esi), v); }
  pc = 0x110a04e7; continue;
 }
 0x110a04e7 => {
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110a0502; continue; }
  pc = 0x110a04f0; continue;
 }
 0x110a04f0 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v: u32 = 0x78u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  cpu.push(0x110a04fe); f_1100ecc0(cpu);
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x2u32.wrapping_add(cpu.esi), v); }
  pc = 0x110a0502; continue;
 }
 0x110a0502 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11174038 => {
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x110a03a0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11174040(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11174040); }
 let mut pc: u32 = 0x11174040;
 loop { match pc {
 0x11174040 => {
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11174048(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11174048); }
 let mut pc: u32 = 0x11174048;
 loop { match pc {
 0x11174048 => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11174050(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11174050); }
 let mut pc: u32 = 0x11174050;
 loop { match pc {
 0x11174050 => {
  { let v: u32 = 0xffffffe6u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11174058(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11174058); }
 let mut pc: u32 = 0x11174058;
 loop { match pc {
 0x11174058 => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11174060(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11174060); }
 let mut pc: u32 = 0x11174060;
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
 0x11174060 => {
  { let v: u32 = 0x1117d0e8u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11174070(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11174070); }
 let mut pc: u32 = 0x11174070;
 loop { match pc {
 0x11174070 => {
  { let v: u32 = 0xfffff8e0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffff8dcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11174083); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11174087(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11174087); }
 let mut pc: u32 = 0x11174087;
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
 0x11174087 => {
  { let v: u32 = 0x1117d148u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111740a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111740a0); }
 let mut pc: u32 = 0x111740a0;
 loop { match pc {
 0x111740a0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x111740ad); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111740b1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111740b1); }
 let mut pc: u32 = 0x111740b1;
 loop { match pc {
 0x111740b1 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x111740be); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111740c2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111740c2); }
 let mut pc: u32 = 0x111740c2;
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
 0x111740c2 => {
  { let v: u32 = 0x1117d170u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111740d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111740d0); }
 let mut pc: u32 = 0x111740d0;
 loop { match pc {
 0x111740d0 => {
  { let v = 0x111870a0u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x111740de); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111740e2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111740e2); }
 let mut pc: u32 = 0x111740e2;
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
 0x111740e2 => {
  { let v: u32 = 0x1117d1a0u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111740f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111740f0); }
 let mut pc: u32 = 0x111740f0;
 loop { match pc {
 0x111740f0 => {
  { let v: u32 = 0xfffffedau32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111740fb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111740fb); }
 let mut pc: u32 = 0x111740fb;
 loop { match pc {
 0x1102bba0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11170428u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = 0xau32.wrapping_add(cpu.ecx); cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x11185664u32); cpu.edx = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.edx, cpu.ebx); }
  { let v: u32 = cpu.ebx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x1102bc19; continue; }
  pc = 0x1102bbd1; continue;
 }
 0x1102bbd1 => {
  { cpu.sub32(cpu.r32(0x1acu32.wrapping_add(cpu.edx)), cpu.ebx); }
  if cpu.zf { pc = 0x1102bc19; continue; }
  pc = 0x1102bbd9; continue;
 }
 0x1102bbd9 => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x2u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x3u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x4u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1102bc63; continue; }
  pc = 0x1102bbec; continue;
 }
 0x1102bbec => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = 0x78u32.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x1102bc5f; continue; }
  pc = 0x1102bc11; continue;
 }
 0x1102bc11 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x1102bc53; continue; }
  pc = 0x1102bc17; continue;
 }
 0x1102bc17 => {
  pc = 0x1102bc4c; continue;
 }
 0x1102bc19 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1102bc63; continue; }
  pc = 0x1102bc22; continue;
 }
 0x1102bc22 => {
  { let v: u32 = cpu.edx.wrapping_add(0x78u32); cpu.edx = v; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1102bc5f; continue; }
  pc = 0x1102bc2a; continue;
 }
 0x1102bc2a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x1102bc5f; continue; }
  pc = 0x1102bc46; continue;
 }
 0x1102bc46 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x1102bc53; continue; }
  pc = 0x1102bc4c; continue;
 }
 0x1102bc4c => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xc8u32.wrapping_add(cpu.esi), v); }
  pc = 0x1102bc53; continue;
 }
 0x1102bc53 => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.edx); cpu.ecx = v; }
  cpu.push(0x1102bc5f); f_11003d70(cpu);
  pc = 0x1102bc5f; continue;
 }
 0x1102bc5f => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1102bc63; continue;
 }
 0x1102bc63 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.ebp)); cpu.edi = (cpu.edi & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.edi as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1102bd18; continue; }
  pc = 0x1102bc70; continue;
 }
 0x1102bc70 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v: u32 = cpu.edi & 0xffffu32; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = 0x78u32.wrapping_add(cpu.ecx); cpu.esi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edi.wrapping_mul(2)); cpu.edx = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x1102bd14; continue; }
  pc = 0x1102bc95; continue;
 }
 0x1102bc95 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x1102bca2; continue; }
  pc = 0x1102bc9b; continue;
 }
 0x1102bc9b => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xc8u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1102bca2; continue;
 }
 0x1102bca2 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.esi)), cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1102bd02; continue; }
  pc = 0x1102bcac; continue;
 }
 0x1102bcac => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x10u32); cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  if cpu.zf { pc = 0x1102bcee; continue; }
  pc = 0x1102bcb9; continue;
 }
 0x1102bcb9 => {
  { let v: u32 = cpu.r32(0x11175030u32); cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.ebp; cpu.push(0x1102bcc2); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x1117505cu32); cpu.push(0x1102bcc9); cpu.call(t);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 1u32); cpu.ecx = v; }
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.ebp; cpu.push(0x1102bcd7); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175060u32); cpu.push(0x1102bcde); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175058u32); cpu.push(0x1102bce5); cpu.call(t);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x1102bd02; continue;
 }
 0x1102bcee => {
  { let v: u32 = cpu.eax.wrapping_add(cpu.eax); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x111750b0u32); cpu.push(0x1102bcf8); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175058u32); cpu.push(0x1102bcff); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x1102bd02; continue;
 }
 0x1102bd02 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u16 = (cpu.edi as u16); cpu.w16(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(2)), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esi), v); }
  pc = 0x1102bd14; continue;
 }
 0x1102bd14 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1102bd18; continue;
 }
 0x1102bd18 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x111740fb => {
  { let v: u32 = 0xfffffed0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x1102bba0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11174106(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11174106); }
 let mut pc: u32 = 0x11174106;
 loop { match pc {
 0x11174106 => {
  { let v: u32 = cpu.r32(0xfffffef0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11174111(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11174111); }
 let mut pc: u32 = 0x11174111;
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
 0x11174111 => {
  { let v: u32 = 0x1117d1c8u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11174120(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11174120); }
 let mut pc: u32 = 0x11174120;
 loop { match pc {
 0x11174120 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11056090(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11174128(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11174128); }
 let mut pc: u32 = 0x11174128;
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
 0x11174128 => {
  { let v: u32 = 0x1117d200u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11174140(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11174140); }
 let mut pc: u32 = 0x11174140;
 loop { match pc {
 0x11174140 => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11056090(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11174148(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11174148); }
 let mut pc: u32 = 0x11174148;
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
 0x11174148 => {
  { let v: u32 = 0x1117d228u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11174160(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11174160); }
 let mut pc: u32 = 0x11174160;
 loop { match pc {
 0x11174160 => {
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11012240(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11174168(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11174168); }
 let mut pc: u32 = 0x11174168;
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
 0x11174168 => {
  { let v: u32 = 0x1117d250u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11174180(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11174180); }
 let mut pc: u32 = 0x11174180;
 loop { match pc {
 0x11174180 => {
  { let v: u32 = 0xfffffc70u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffbd4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11174193); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11174197(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11174197); }
 let mut pc: u32 = 0x11174197;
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
 0x11174197 => {
  { let v: u32 = 0x1117d278u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111741b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111741b0); }
 let mut pc: u32 = 0x111741b0;
 loop { match pc {
 0x111741b0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x111741b9); f_11162dd8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111741bb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111741bb); }
 let mut pc: u32 = 0x111741bb;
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
 0x111741bb => {
  { let v: u32 = 0x1117d2a0u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111741d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111741d0); }
 let mut pc: u32 = 0x111741d0;
 loop { match pc {
 0x111741d0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x4u32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111741db(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111741db); }
 let mut pc: u32 = 0x111741db;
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
 0x111741db => {
  { let v: u32 = 0x1117d2c8u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111741f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111741f0); }
 let mut pc: u32 = 0x111741f0;
 loop { match pc {
 0x111741f0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x111741f9); f_11162dd8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111741fb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111741fb); }
 let mut pc: u32 = 0x111741fb;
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
 0x111741fb => {
  { let v: u32 = 0x1117d2f0u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11174210(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11174210); }
 let mut pc: u32 = 0x11174210;
 loop { match pc {
 0x11174210 => {
  { let v: u32 = 0xfffffe64u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1112c1d0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117421b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117421b); }
 let mut pc: u32 = 0x1117421b;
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
 0x1117421b => {
  { let v: u32 = 0x1117d318u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11174230(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11174230); }
 let mut pc: u32 = 0x11174230;
 loop { match pc {
 0x11174230 => {
  { let v: u32 = 0xfffffe4au32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117423b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117423b); }
 let mut pc: u32 = 0x1117423b;
 loop { match pc {
 0x1117423b => {
  { let v: u32 = 0xfffffe50u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11174246(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11174246); }
 let mut pc: u32 = 0x11174246;
 loop { match pc {
 0x110b4930 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x110b4967; continue; }
  pc = 0x110b4941; continue;
 }
 0x110b4941 => {
  { cpu.sub32(cpu.r32(0x1acu32.wrapping_add(cpu.ecx)), cpu.ebx); }
  if cpu.zf { pc = 0x110b4967; continue; }
  pc = 0x110b4949; continue;
 }
 0x110b4949 => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0xau32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0xbu32.wrapping_add(cpu.esi), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u16 = cpu.r16(0x8u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110b497d; continue; }
  pc = 0x110b495c; continue;
 }
 0x110b495c => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v: u32 = 0x78u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  pc = 0x110b4974; continue;
 }
 0x110b4967 => {
  { let v: u16 = cpu.r16(0x8u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110b497d; continue; }
  pc = 0x110b4970; continue;
 }
 0x110b4970 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x78u32); cpu.ecx = v; }
  pc = 0x110b4974; continue;
 }
 0x110b4974 => {
  cpu.push(0x110b4979); f_1100ecc0(cpu);
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x110b497d; continue;
 }
 0x110b497d => {
  { let v: u16 = cpu.r16(0x8u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110b49cd; continue; }
  pc = 0x110b4986; continue;
 }
 0x110b4986 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x78u32); cpu.edx = v; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110b49c9; continue; }
  pc = 0x110b4994; continue;
 }
 0x110b4994 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x110b49c9; continue; }
  pc = 0x110b49b0; continue;
 }
 0x110b49b0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x110b49bd; continue; }
  pc = 0x110b49b6; continue;
 }
 0x110b49b6 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xc8u32.wrapping_add(cpu.edi), v); }
  pc = 0x110b49bd; continue;
 }
 0x110b49bd => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.edx); cpu.ecx = v; }
  cpu.push(0x110b49c9); f_11003d70(cpu);
  pc = 0x110b49c9; continue;
 }
 0x110b49c9 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x110b49cd; continue;
 }
 0x110b49cd => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.ebx); }
  if cpu.zf { pc = 0x110b4a03; continue; }
  pc = 0x110b49d7; continue;
 }
 0x110b49d7 => {
  { cpu.sub32(cpu.r32(0x1acu32.wrapping_add(cpu.edx)), cpu.ebx); }
  if cpu.zf { pc = 0x110b4a03; continue; }
  pc = 0x110b49df; continue;
 }
 0x110b49df => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x5u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x6u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110b4a4d; continue; }
  pc = 0x110b49f2; continue;
 }
 0x110b49f2 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x78u32); cpu.ecx = v; }
  cpu.push(0x110b4a01); f_1100ecc0(cpu);
  pc = 0x110b4a49; continue;
 }
 0x110b4a03 => {
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110b4a4d; continue; }
  pc = 0x110b4a0c; continue;
 }
 0x110b4a0c => {
  { let v: u32 = cpu.edx.wrapping_add(0x78u32); cpu.edx = v; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110b4a49; continue; }
  pc = 0x110b4a14; continue;
 }
 0x110b4a14 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x110b4a49; continue; }
  pc = 0x110b4a30; continue;
 }
 0x110b4a30 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x110b4a3d; continue; }
  pc = 0x110b4a36; continue;
 }
 0x110b4a36 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xc8u32.wrapping_add(cpu.edi), v); }
  pc = 0x110b4a3d; continue;
 }
 0x110b4a3d => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.edx); cpu.ecx = v; }
  cpu.push(0x110b4a49); f_11003d70(cpu);
  pc = 0x110b4a49; continue;
 }
 0x110b4a49 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x2u32.wrapping_add(cpu.esi), v); }
  pc = 0x110b4a4d; continue;
 }
 0x110b4a4d => {
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110b4a9d; continue; }
  pc = 0x110b4a56; continue;
 }
 0x110b4a56 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x78u32); cpu.edx = v; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110b4a99; continue; }
  pc = 0x110b4a64; continue;
 }
 0x110b4a64 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x110b4a99; continue; }
  pc = 0x110b4a80; continue;
 }
 0x110b4a80 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x110b4a8d; continue; }
  pc = 0x110b4a86; continue;
 }
 0x110b4a86 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xc8u32.wrapping_add(cpu.edi), v); }
  pc = 0x110b4a8d; continue;
 }
 0x110b4a8d => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.edx); cpu.ecx = v; }
  cpu.push(0x110b4a99); f_11003d70(cpu);
  pc = 0x110b4a99; continue;
 }
 0x110b4a99 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x2u32.wrapping_add(cpu.esi), v); }
  pc = 0x110b4a9d; continue;
 }
 0x110b4a9d => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11174246 => {
  { let v: u32 = 0xfffffe48u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x110b4930; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11174251(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11174251); }
 let mut pc: u32 = 0x11174251;
 loop { match pc {
 0x11174251 => {
  { let v: u32 = 0xfffffe4au32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117425c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117425c); }
 let mut pc: u32 = 0x1117425c;
 loop { match pc {
 0x1117425c => {
  { let v: u32 = cpu.r32(0xfffffdfcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11174267(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11174267); }
 let mut pc: u32 = 0x11174267;
 loop { match pc {
 0x11174267 => {
  { let v: u32 = 0xfffffe06u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11174272(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11174272); }
 let mut pc: u32 = 0x11174272;
 loop { match pc {
 0x11174272 => {
  { let v: u32 = 0xfffffe04u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117427d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117427d); }
 let mut pc: u32 = 0x1117427d;
 loop { match pc {
 0x1117427d => {
  { let v: u32 = 0xfffffe1au32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11174288(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11174288); }
 let mut pc: u32 = 0x11174288;
 loop { match pc {
 0x11174288 => {
  { let v: u32 = 0xfffffe20u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11174293(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11174293); }
 let mut pc: u32 = 0x11174293;
 loop { match pc {
 0x11174293 => {
  { let v: u32 = 0xfffffe04u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1109c150(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117429e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117429e); }
 let mut pc: u32 = 0x1117429e;
 loop { match pc {
 0x1117429e => {
  { let v: u32 = 0xfffffed2u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1109c150(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111742a9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111742a9); }
 let mut pc: u32 = 0x111742a9;
 loop { match pc {
 0x110b5590 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = 0x50u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  if cpu.zf { pc = 0x110b55c6; continue; }
  pc = 0x110b55a4; continue;
 }
 0x110b55a4 => {
  { cpu.sub32(cpu.r32(0x1acu32.wrapping_add(cpu.eax)), cpu.ebx); }
  if cpu.zf { pc = 0x110b55c6; continue; }
  pc = 0x110b55ac; continue;
 }
 0x110b55ac => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.edi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110b55da; continue; }
  pc = 0x110b55be; continue;
 }
 0x110b55be => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  pc = 0x110b55cf; continue;
 }
 0x110b55c6 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110b55df; continue; }
  pc = 0x110b55ce; continue;
 }
 0x110b55ce => {
  { let v = cpu.ecx; cpu.push(v); }
  pc = 0x110b55cf; continue;
 }
 0x110b55cf => {
  { let v: u32 = 0x78u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  cpu.push(0x110b55d7); f_1100ecc0(cpu);
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x110b55da; continue;
 }
 0x110b55da => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  pc = 0x110b55df; continue;
 }
 0x110b55df => {
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = 0x56u32.wrapping_add(cpu.ebp); cpu.esi = v; }
  if cpu.zf { pc = 0x110b560c; continue; }
  pc = 0x110b55e6; continue;
 }
 0x110b55e6 => {
  { cpu.sub32(cpu.r32(0x1acu32.wrapping_add(cpu.eax)), cpu.ebx); }
  if cpu.zf { pc = 0x110b560c; continue; }
  pc = 0x110b55ee; continue;
 }
 0x110b55ee => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x2u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x3u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110b5620; continue; }
  pc = 0x110b5600; continue;
 }
 0x110b5600 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x78u32); cpu.ecx = v; }
  pc = 0x110b5618; continue;
 }
 0x110b560c => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110b5625; continue; }
  pc = 0x110b5614; continue;
 }
 0x110b5614 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x78u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  pc = 0x110b5618; continue;
 }
 0x110b5618 => {
  cpu.push(0x110b561d); f_1100ecc0(cpu);
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x110b5620; continue;
 }
 0x110b5620 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  pc = 0x110b5625; continue;
 }
 0x110b5625 => {
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x110b563b; continue; }
  pc = 0x110b5629; continue;
 }
 0x110b5629 => {
  { cpu.sub32(cpu.r32(0x1acu32.wrapping_add(cpu.eax)), cpu.ebx); }
  if cpu.zf { pc = 0x110b563b; continue; }
  pc = 0x110b5631; continue;
 }
 0x110b5631 => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x2u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x3u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x4u32.wrapping_add(cpu.esi), v); }
  pc = 0x110b563b; continue;
 }
 0x110b563b => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110b5642); f_1101cf50(cpu);
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110b565c; continue; }
  pc = 0x110b564a; continue;
 }
 0x110b564a => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x78u32.wrapping_add(cpu.edx); cpu.ecx = v; }
  cpu.push(0x110b5659); f_1100ecc0(cpu);
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x110b565c; continue;
 }
 0x110b565c => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x110b5677; continue; }
  pc = 0x110b5665; continue;
 }
 0x110b5665 => {
  { cpu.sub32(cpu.r32(0x1acu32.wrapping_add(cpu.eax)), cpu.ebx); }
  if cpu.zf { pc = 0x110b5677; continue; }
  pc = 0x110b566d; continue;
 }
 0x110b566d => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x4u32.wrapping_add(cpu.edi), v); }
  pc = 0x110b5677; continue;
 }
 0x110b5677 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110b567e); f_1101cf50(cpu);
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.edi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110b5697; continue; }
  pc = 0x110b5686; continue;
 }
 0x110b5686 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v: u32 = 0x78u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  cpu.push(0x110b5694); f_1100ecc0(cpu);
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x110b5697; continue;
 }
 0x110b5697 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v: u32 = 0x3cu32.wrapping_add(cpu.ebp); cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x110b56b5; continue; }
  pc = 0x110b56a3; continue;
 }
 0x110b56a3 => {
  { cpu.sub32(cpu.r32(0x1acu32.wrapping_add(cpu.eax)), cpu.ebx); }
  if cpu.zf { pc = 0x110b56b5; continue; }
  pc = 0x110b56ab; continue;
 }
 0x110b56ab => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x2u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x3u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x4u32.wrapping_add(cpu.esi), v); }
  pc = 0x110b56b5; continue;
 }
 0x110b56b5 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110b56bc); f_1101cf50(cpu);
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110b56c3); f_11028d50(cpu);
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110b56ca); f_1101cf50(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x111742a9 => {
  { let v: u32 = 0xfffffe98u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x110b5590; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111742b4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111742b4); }
 let mut pc: u32 = 0x111742b4;
 loop { match pc {
 0x111742b4 => {
  { let v: u32 = cpu.r32(0xfffffdf8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_11034de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111742bf(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111742bf); }
 let mut pc: u32 = 0x111742bf;
 loop { match pc {
 0x111742bf => {
  { let v: u32 = cpu.r32(0xfffffdf8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x16u32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111742cd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111742cd); }
 let mut pc: u32 = 0x111742cd;
 loop { match pc {
 0x111742cd => {
  { let v: u32 = cpu.r32(0xfffffdf8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x1cu32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111742db(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111742db); }
 let mut pc: u32 = 0x111742db;
 loop { match pc {
 0x111742db => {
  { let v: u32 = 0xfffffe04u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111742e6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111742e6); }
 let mut pc: u32 = 0x111742e6;
 loop { match pc {
 0x111742e6 => {
  { let v: u32 = 0xfffffe1au32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111742f1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111742f1); }
 let mut pc: u32 = 0x111742f1;
 loop { match pc {
 0x111742f1 => {
  { let v: u32 = 0xfffffe20u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111742fc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111742fc); }
 let mut pc: u32 = 0x111742fc;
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
 0x111742fc => {
  { let v: u32 = 0x1117d340u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11174310(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11174310); }
 let mut pc: u32 = 0x11174310;
 loop { match pc {
 0x11174310 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1117431d); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11174321(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11174321); }
 let mut pc: u32 = 0x11174321;
 loop { match pc {
 0x11174321 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x3au32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117432c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117432c); }
 let mut pc: u32 = 0x1117432c;
 loop { match pc {
 0x1117432c => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x40u32); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11174337(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11174337); }
 let mut pc: u32 = 0x11174337;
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
 0x11174337 => {
  { let v: u32 = 0x1117d3f0u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11174350(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11174350); }
 let mut pc: u32 = 0x11174350;
 loop { match pc {
 0x11174350 => {
  { let v: u32 = 0xfffffc70u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffc6cu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11174363); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11174367(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11174367); }
 let mut pc: u32 = 0x11174367;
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
 0x11174367 => {
  { let v: u32 = 0x1117d428u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11174374(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11174374); }
 let mut pc: u32 = 0x11174374;
 loop { match pc {
 0x11174374 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x1u32; cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1117438d; continue; }
  pc = 0x11174382; continue;
 }
 0x11174382 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x8u32); cpu.ecx = v; }
  f_1116e914(cpu); return;
 }
 0x1117438d => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117438e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117438e); }
 let mut pc: u32 = 0x1117438e;
 loop { match pc {
 0x1117438e => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11174396); f_11162dd8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11174398(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11174398); }
 let mut pc: u32 = 0x11174398;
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
 0x11174398 => {
  { let v: u32 = 0x1117d450u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111743a4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111743a4); }
 let mut pc: u32 = 0x111743a4;
 loop { match pc {
 0x111743a4 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x1u32; cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x111743bd; continue; }
  pc = 0x111743b2; continue;
 }
 0x111743b2 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x8u32); cpu.ecx = v; }
  f_1116e914(cpu); return;
 }
 0x111743bd => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111743be(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111743be); }
 let mut pc: u32 = 0x111743be;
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
 0x111743be => {
  { let v: u32 = 0x1117d480u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111743c8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111743c8); }
 let mut pc: u32 = 0x111743c8;
 loop { match pc {
 0x111743c8 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1116f36b(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111743d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111743d0); }
 let mut pc: u32 = 0x111743d0;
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
 0x111743d0 => {
  { let v: u32 = 0x1117d4a8u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111743dc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111743dc); }
 let mut pc: u32 = 0x111743dc;
 loop { match pc {
 0x111743dc => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x1u32; cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x111743f5; continue; }
  pc = 0x111743ea; continue;
 }
 0x111743ea => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xcu32); cpu.ecx = v; }
  f_1116e914(cpu); return;
 }
 0x111743f5 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111743f6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111743f6); }
 let mut pc: u32 = 0x111743f6;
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
 0x111743f6 => {
  { let v: u32 = 0x1117d4d0u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11174400(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11174400); }
 let mut pc: u32 = 0x11174400;
 loop { match pc {
 0x11174400 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x1u32; cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11174419; continue; }
  pc = 0x1117440e; continue;
 }
 0x1117440e => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xcu32); cpu.ecx = v; }
  f_1116e914(cpu); return;
 }
 0x11174419 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117441a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117441a); }
 let mut pc: u32 = 0x1117441a;
 loop { match pc {
 0x1117441a => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11174422); f_11162dd8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11174424(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11174424); }
 let mut pc: u32 = 0x11174424;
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
 0x11174424 => {
  { let v: u32 = 0x1117d4f8u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1100ec44(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1100ec44); }
 let mut pc: u32 = 0x1100ec44;
 loop { match pc {
 0x1100ec44 => {
  cpu.unimplemented(0x1100ec44, "Hlt");
  cpu.unimplemented(0x1100ec45, "In");
  { let v: u32 = cpu.adc32(cpu.ebp, cpu.edx); cpu.ebp = v; }
  cpu.unimplemented(0x1100ec49, "In");
  { let v: u32 = cpu.adc32(cpu.r32(0x0u32.wrapping_add(cpu.edi)), cpu.ebx); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.edx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = (cpu.ebx as u8) & ((cpu.ecx >> 8) as u8); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.edx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  cpu.unimplemented(0x1100ec54, "In");
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.edx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { cpu.sub8((cpu.eax as u8), 0xe9u8); }
  { let v: u8 = cpu.add8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), (cpu.edx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let a = cpu.esp; let b = cpu.eax; { let v: u32 = b; cpu.esp = v; } { let v: u32 = a; cpu.eax = v; } }
  cpu.call(0xfaecfd62); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11014044(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11014044); }
 let mut pc: u32 = 0x11014044;
 loop { match pc {
 0x11014044 => {
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x1101433d; continue; }
  pc = 0x1101404c; continue;
 }
 0x1101404c => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x1101405c; continue; }
  pc = 0x11014053; continue;
 }
 0x11014053 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x1101433d; continue; }
  pc = 0x1101405c; continue;
 }
 0x1101405c => {
  { let v: u32 = cpu.r32(0x111866e4u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x1101433d; continue; }
  pc = 0x11014069; continue;
 }
 0x11014069 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 5u32); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x14u32; cpu.push(v); }
  cpu.push(0x1101408e); f_110144a0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 0x1101433d => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11016e00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11016e00); }
 let mut pc: u32 = 0x11016e00;
 loop { match pc {
 0x11016e00 => {
  { let v: u32 = cpu.r32(0x111855d8u32); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x11016e20; continue; }
  pc = 0x11016e0a; continue;
 }
 0x11016e0a => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11016e14); f_1112dae0(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11016e20; continue; }
  pc = 0x11016e18; continue;
 }
 0x11016e18 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x11016e20 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11016f10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11016f10); }
 let mut pc: u32 = 0x11016f10;
 loop { match pc {
 0x11016f10 => {
  { let v: u32 = cpu.r32(0x111855d8u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11016f1b); f_11016f30(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11020c20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11020c20); }
 let mut pc: u32 = 0x11020c20;
 loop { match pc {
 0x11020c20 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)) & cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = (cpu.edx as u8).wrapping_add(cpu.r8(0x0u32.wrapping_add(cpu.ecx))); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)).wrapping_sub(cpu.ecx); cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = (cpu.edx as u8).wrapping_add(cpu.r8(0x0u32.wrapping_add(cpu.ecx))); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)) ^ cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = (cpu.edx as u8).wrapping_add(cpu.r8(0x0u32.wrapping_add(cpu.ecx))); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ebx)), cpu.ecx); }
  { let v: u8 = (cpu.edx as u8).wrapping_add(cpu.r8(0x0u32.wrapping_add(cpu.ecx))); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.eax = v; }
  { let v: u32 = cpu.adc32(cpu.r32(0xbu32.wrapping_add(cpu.ecx)), cpu.ecx); cpu.w32(0xbu32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = (cpu.edx as u8).wrapping_add(cpu.r8(0x0u32.wrapping_add(cpu.ecx))); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.or32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.eax = v; }
  { let v: u32 = cpu.adc32(cpu.r32(0xbu32.wrapping_add(cpu.ecx)), cpu.ebx); cpu.w32(0xbu32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = (cpu.edx as u8).wrapping_add(cpu.r8(0x0u32.wrapping_add(cpu.ecx))); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.popad(); }
  { let v: u32 = cpu.or32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.eax = v; }
  { let v: u32 = cpu.adc32(cpu.r32(0xbu32.wrapping_add(cpu.ecx)), cpu.ebp); cpu.w32(0xbu32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = cpu.add8((cpu.edx as u8), cpu.r8(0x0u32.wrapping_add(cpu.ecx))); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  if !cpu.of { pc = 0x11020c55; continue; }
  pc = 0x11020c4a; continue;
 }
 0x11020c4a => {
  { let v: u8 = cpu.add8((cpu.edx as u8), cpu.r8(0x0u32.wrapping_add(cpu.ecx))); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  if !cpu.sf { pc = 0x11020c59; continue; }
  pc = 0x11020c4e; continue;
 }
 0x11020c4e => {
  { let v: u8 = (cpu.edx as u8).wrapping_add(cpu.r8(0x0u32.wrapping_add(cpu.ecx))); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)) | 0xb891102u32; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = (cpu.edx as u8).wrapping_add(cpu.r8(0x0u32.wrapping_add(cpu.ecx))); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let a = cpu.ecx; let b = cpu.eax; { let v: u32 = b; cpu.ecx = v; } { let v: u32 = a; cpu.eax = v; } }
  pc = 0x11020c59; continue;
 }
 0x11020c55 => {
  { let v: u32 = cpu.or32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.eax = v; }
  { let v: u32 = cpu.adc32(cpu.r32(0xa111020bu32.wrapping_add(cpu.ecx)), cpu.edx); cpu.w32(0xa111020bu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.or32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.eax = v; }
  { let v: u32 = cpu.adc32(cpu.r32(0x611020bu32.wrapping_add(cpu.ecx)), cpu.ebp); cpu.w32(0x611020bu32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = cpu.or8((cpu.eax as u8), 0x2u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.adc32(cpu.r32(0xc911020bu32.wrapping_add(cpu.ecx)), cpu.esi); cpu.w32(0xc911020bu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.or32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.eax = v; }
  { let v: u32 = cpu.adc32(cpu.ecx, cpu.edx); cpu.ecx = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.eax = v; }
  { let v: u32 = cpu.adc32(cpu.r32(0xc111020bu32.wrapping_add(cpu.ecx)), cpu.edi); cpu.w32(0xc111020bu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.or32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.eax = v; }
  { let v: u32 = cpu.adc32(cpu.ecx, cpu.ebx); cpu.ecx = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.eax = v; }
  { let v: u32 = cpu.adc32(cpu.ecx, cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.eax = v; }
  { let v: u32 = cpu.adc32(cpu.r32(0xe911020bu32.wrapping_add(cpu.ecx)), cpu.ebx); cpu.w32(0xe911020bu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.or32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.eax = v; }
  { let v: u32 = cpu.adc32(cpu.ecx, cpu.esi); cpu.ecx = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.eax = v; }
  { let v: u32 = cpu.adc32(cpu.ecx, cpu.edi); cpu.ecx = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.eax = v; }
  { let v: u32 = cpu.adc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = cpu.or8((cpu.eax as u8), 0x2u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.adc32(cpu.r32(0x90909090u32.wrapping_add(cpu.eax)), cpu.edx); cpu.w32(0x90909090u32.wrapping_add(cpu.eax), v); }
  {  }
  {  }
  {  }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x39eu32.wrapping_add(cpu.esi)), 0xffffffffu32); }
  if cpu.zf { pc = 0x11020ce4; continue; }
  pc = 0x11020caf; continue;
 }
 0x11020c59 => {
  { let v: u32 = cpu.or32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.eax = v; }
  { let v: u32 = cpu.adc32(cpu.r32(0xa911020bu32.wrapping_add(cpu.ecx)), cpu.esp); cpu.w32(0xa911020bu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.or32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.eax = v; }
  { let v: u32 = cpu.adc32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = cpu.or8((cpu.eax as u8), 0x2u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.adc32(cpu.r32(0xc911020bu32.wrapping_add(cpu.ecx)), cpu.esi); cpu.w32(0xc911020bu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.or32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.eax = v; }
  { let v: u32 = cpu.adc32(cpu.ecx, cpu.edx); cpu.ecx = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.eax = v; }
  { let v: u32 = cpu.adc32(cpu.r32(0xc111020bu32.wrapping_add(cpu.ecx)), cpu.edi); cpu.w32(0xc111020bu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.or32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.eax = v; }
  { let v: u32 = cpu.adc32(cpu.ecx, cpu.ebx); cpu.ecx = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.eax = v; }
  { let v: u32 = cpu.adc32(cpu.ecx, cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.eax = v; }
  { let v: u32 = cpu.adc32(cpu.r32(0xe911020bu32.wrapping_add(cpu.ecx)), cpu.ebx); cpu.w32(0xe911020bu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.or32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.eax = v; }
  { let v: u32 = cpu.adc32(cpu.ecx, cpu.esi); cpu.ecx = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.eax = v; }
  { let v: u32 = cpu.adc32(cpu.ecx, cpu.edi); cpu.ecx = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.eax = v; }
  { let v: u32 = cpu.adc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = cpu.or8((cpu.eax as u8), 0x2u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.adc32(cpu.r32(0x90909090u32.wrapping_add(cpu.eax)), cpu.edx); cpu.w32(0x90909090u32.wrapping_add(cpu.eax), v); }
  {  }
  {  }
  {  }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x39eu32.wrapping_add(cpu.esi)), 0xffffffffu32); }
  if cpu.zf { pc = 0x11020ce4; continue; }
  pc = 0x11020caf; continue;
 }
 0x11020caf => {
  { let v: u32 = cpu.r32(0x1dcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_add(0xa4u32); cpu.eax = v; }
  { let v = 0x7au32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x11020cc7); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0xffffffffu32); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  if cpu.zf { pc = 0x11020cda; continue; }
  pc = 0x11020cd0; continue;
 }
 0x11020cd0 => {
  cpu.push(0x11020cd5); f_110ff2f0(cpu);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11020cda => {
  cpu.push(0x11020cdf); f_110fcb60(cpu);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11020ce4 => {
  { cpu.sub16(cpu.r16(0x1ecu32.wrapping_add(cpu.esi)), 0x0u16); }
  if !cpu.zf { pc = 0x11020cf8; continue; }
  pc = 0x11020cee; continue;
 }
 0x11020cee => {
  { cpu.sub16(cpu.r16(0x1e8u32.wrapping_add(cpu.esi)), 0x0u16); }
  if cpu.zf { pc = 0x11020d25; continue; }
  pc = 0x11020cf8; continue;
 }
 0x11020cf8 => {
  { let v: u32 = cpu.r32(0x1dcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  cpu.push(0x11020d09); f_11121000(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11020d19; continue; }
  pc = 0x11020d0d; continue;
 }
 0x11020d0d => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x11020d14); f_1111bd30(cpu);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11020d19 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x1cu32.wrapping_add(cpu.edx)); cpu.push(0x11020d20); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11020d25 => {
  { let v: u32 = cpu.r32(0x2d4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11020d97; continue; }
  pc = 0x11020d2f; continue;
 }
 0x11020d2f => {
  { let v: u32 = cpu.r32(0x1dcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_add(0xa4u32); cpu.eax = v; }
  { let v = 0x64u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x11020d47); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11020d52); f_1116213a(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x4u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1117f218u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf32(0x111751ccu32); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x8u32.wrapping_add(cpu.esp)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x11020d97; continue; }
  pc = 0x11020d71; continue;
 }
 0x11020d71 => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11020d92); f_11116cc0(cpu);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11020d97 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x11020da0); f_1111edb0(cpu);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11020ca0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11020ca0); }
 let mut pc: u32 = 0x11020ca0;
 loop { match pc {
 0x11020ca0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x39eu32.wrapping_add(cpu.esi)), 0xffffffffu32); }
  if cpu.zf { pc = 0x11020ce4; continue; }
  pc = 0x11020caf; continue;
 }
 0x11020caf => {
  { let v: u32 = cpu.r32(0x1dcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_add(0xa4u32); cpu.eax = v; }
  { let v = 0x7au32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x11020cc7); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0xffffffffu32); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  if cpu.zf { pc = 0x11020cda; continue; }
  pc = 0x11020cd0; continue;
 }
 0x11020cd0 => {
  cpu.push(0x11020cd5); f_110ff2f0(cpu);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11020cda => {
  cpu.push(0x11020cdf); f_110fcb60(cpu);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11020ce4 => {
  { cpu.sub16(cpu.r16(0x1ecu32.wrapping_add(cpu.esi)), 0x0u16); }
  if !cpu.zf { pc = 0x11020cf8; continue; }
  pc = 0x11020cee; continue;
 }
 0x11020cee => {
  { cpu.sub16(cpu.r16(0x1e8u32.wrapping_add(cpu.esi)), 0x0u16); }
  if cpu.zf { pc = 0x11020d25; continue; }
  pc = 0x11020cf8; continue;
 }
 0x11020cf8 => {
  { let v: u32 = cpu.r32(0x1dcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  cpu.push(0x11020d09); f_11121000(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11020d19; continue; }
  pc = 0x11020d0d; continue;
 }
 0x11020d0d => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x11020d14); f_1111bd30(cpu);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11020d19 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x1cu32.wrapping_add(cpu.edx)); cpu.push(0x11020d20); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11020d25 => {
  { let v: u32 = cpu.r32(0x2d4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11020d97; continue; }
  pc = 0x11020d2f; continue;
 }
 0x11020d2f => {
  { let v: u32 = cpu.r32(0x1dcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_add(0xa4u32); cpu.eax = v; }
  { let v = 0x64u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x11020d47); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11020d52); f_1116213a(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x4u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1117f218u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf32(0x111751ccu32); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x8u32.wrapping_add(cpu.esp)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x11020d97; continue; }
  pc = 0x11020d71; continue;
 }
 0x11020d71 => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11020d92); f_11116cc0(cpu);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11020d97 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x11020da0); f_1111edb0(cpu);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11021674(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11021674); }
 let mut pc: u32 = 0x11021674;
 loop { match pc {
 0x11021674 => {
  { let v: u32 = cpu.imul2_32(cpu.r32(0x15711102u32), 0x15791102u32); cpu.edx = v; }
  { let v: u8 = cpu.add8((cpu.edx as u8), cpu.r8(0x0u32.wrapping_add(cpu.ecx))); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.adc32(cpu.r32(0x15891102u32), 0x15911102u32); cpu.w32(0x15891102u32, v); }
  { let v: u8 = cpu.add8((cpu.edx as u8), cpu.r8(0x0u32.wrapping_add(cpu.ecx))); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v: u32 = cpu.adc32(cpu.eax, 0x15a11102u32); cpu.eax = v; }
  { let v: u8 = (cpu.edx as u8).wrapping_add(cpu.r8(0x0u32.wrapping_add(cpu.ecx))); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.and32(cpu.eax, 0xb1110215u32); }
  { let v: u32 = cpu.adc32(cpu.eax, 0x15b91102u32); cpu.eax = v; }
  { let v: u8 = cpu.add8((cpu.edx as u8), cpu.r8(0x0u32.wrapping_add(cpu.ecx))); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.rcl32(cpu.r32(0x15c91102u32), 2u32); cpu.w32(0x15c91102u32, v); }
  { let v: u32 = cpu.adc32(cpu.ecx, cpu.edx); cpu.ecx = v; }
  { let v: u32 = cpu.adc32(cpu.eax, 0x15d91102u32); cpu.eax = v; }
  { let v: u8 = cpu.add8((cpu.edx as u8), cpu.r8(0x0u32.wrapping_add(cpu.ecx))); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  cpu.call(0x21318ca); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11025ec0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11025ec0); }
 let mut pc: u32 = 0x11025ec0;
 loop { match pc {
 0x11025ec0 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0xfffffdecu32.wrapping_add(cpu.ecx); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x214u32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x11025ed5); f_11025f20(cpu);
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x11025edc); f_1116e914(cpu);
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.esp)), 0x1u8); }
  if cpu.zf { pc = 0x11025eec; continue; }
  pc = 0x11025ee3; continue;
 }
 0x11025ee3 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x11025ee9); f_11162dd8(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x11025eec; continue;
 }
 0x11025eec => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11028738(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11028738); }
 let mut pc: u32 = 0x11028738;
 loop { match pc {
 0x11028738 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.and8(cpu.r8(0x0u32.wrapping_add(cpu.edx)), (cpu.eax as u8)); }
  { let v: u32 = cpu.adc32(cpu.r32(0x8d110284u32.wrapping_add(cpu.edx)), cpu.ebp); cpu.w32(0x8d110284u32.wrapping_add(cpu.edx), v); }
  { cpu.and8(cpu.r8(0x0u32.wrapping_add(cpu.edx)), (cpu.eax as u8)); }
  { let v: u32 = cpu.adc32(cpu.eax, cpu.edi); cpu.eax = v; }
  { let a = cpu.r8(0x0u32.wrapping_add(cpu.edx)); let b = (cpu.eax as u8); { let v: u8 = b; cpu.w8(0x0u32.wrapping_add(cpu.edx), v); } { let v: u8 = a; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; } }
  { let v: u32 = cpu.adc32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.eax))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.eax = v; }
  {  }
  {  }
  {  }
  f_11028820(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1102a8d4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1102a8d4); }
 let mut pc: u32 = 0x1102a8d4;
 loop { match pc {
 0x1102a8d4 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { cpu.push(0x2b); }
  { let v: u8 = (cpu.eax as u8).wrapping_add(cpu.r8(0x0u32.wrapping_add(cpu.esi))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.esi))); cpu.eax = v; }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x6u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { let v: u32 = cpu.add32(cpu.eax, 0x90909090u32); cpu.eax = v; }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  f_1102a900(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1102d478(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1102d478); }
 let mut pc: u32 = 0x1102d478;
 loop { match pc {
 0x1102d478 => {
  { let v: u8 = cpu.r8(0x5050505u32).wrapping_add((cpu.eax as u8)); cpu.w8(0x5050505u32, v); }
  { let v: u32 = cpu.eax.wrapping_add(0x5050505u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x5050505u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x5050505u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x5050505u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x5050505u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x5050505u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x5050505u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x5050505u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x5050505u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x5050505u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x5050505u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x5050505u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x5050505u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x5050505u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x5050505u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x5050505u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x5050505u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x5050505u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x5050505u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x5050505u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x5050505u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x5050505u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x5050505u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x1050505u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x5050205u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x5050505u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x5050505u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x5050505u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x5050505u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x5050505u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x5050505u32)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x5050505u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x5050505u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x5050505u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x5050505u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x5050505u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x5050505u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x5050505u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x5050505u32); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x5u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.add32(cpu.eax, 0x90900405u32); cpu.eax = v; }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  f_1102d550(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11037efc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11037efc); }
 let mut pc: u32 = 0x11037efc;
 loop { match pc {
 0x11037efc => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x2u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.add8((cpu.eax as u8), 0x3u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  {  }
  {  }
  {  }
  {  }
  f_11037f10(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11038060(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11038060); }
 let mut pc: u32 = 0x11038060;
 loop { match pc {
 0x11038060 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x2u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.add8((cpu.eax as u8), 0x3u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  f_11038080(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1103b26c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1103b26c); }
 let mut pc: u32 = 0x1103b26c;
 loop { match pc {
 0x1103b26c => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.eax.wrapping_add(0x5050502u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x5050505u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x5030505u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x5050505u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x5050505u32); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0x4050505u32); cpu.eax = v; }
  {  }
  {  }
  {  }
  {  }
  f_1103b290(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1103e1fc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1103e1fc); }
 let mut pc: u32 = 0x1103e1fc;
 loop { match pc {
 0x1103e1fc => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.eax.wrapping_add(0x5050502u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x5050505u32)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x5050505u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x5050505u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x5050505u32); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0x90040505u32); cpu.eax = v; }
  {  }
  {  }
  {  }
  f_1103e220(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110428ec(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110428ec); }
 let mut pc: u32 = 0x110428ec;
 loop { match pc {
 0x110428ec => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x2u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.add8((cpu.eax as u8), 0x3u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  {  }
  {  }
  {  }
  {  }
  f_11042910(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11043a78(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11043a78); }
 let mut pc: u32 = 0x11043a78;
 loop { match pc {
 0x11043a78 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.eax.wrapping_add(0x5050502u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x5050505u32)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x5050505u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x5050505u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x5050505u32); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0x90040505u32); cpu.eax = v; }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  f_11043aa0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11045678(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11045678); }
 let mut pc: u32 = 0x11045678;
 loop { match pc {
 0x11045678 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { cpu.push(0x2b); }
  { let v: u8 = (cpu.eax as u8).wrapping_add(cpu.r8(0x0u32.wrapping_add(cpu.esi))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.esi))); cpu.eax = v; }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x6u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { let v: u32 = cpu.add32(cpu.eax, 0x90909090u32); cpu.eax = v; }
  {  }
  {  }
  {  }
  {  }
  f_110456a0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1104859c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1104859c); }
 let mut pc: u32 = 0x1104859c;
 loop { match pc {
 0x1104859c => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x2u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.add8((cpu.eax as u8), 0x3u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  {  }
  {  }
  {  }
  {  }
  f_110485c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1104a630(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1104a630); }
 let mut pc: u32 = 0x1104a630;
 loop { match pc {
 0x1104a630 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1104a63a); f_110865d0(cpu);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1106a040(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1106a040); }
 let mut pc: u32 = 0x1106a040;
 loop { match pc {
 0x1106a040 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11076bc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11076bc0); }
 let mut pc: u32 = 0x11076bc0;
 loop { match pc {
 0x11076bc0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  cpu.push(0x11076bc9); f_110338e0(cpu);
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107aba0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107aba0); }
 let mut pc: u32 = 0x1107aba0;
 loop { match pc {
 0x1107aba0 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x1107aba8); f_11087710(cpu);
  { let v: u32 = cpu.r32(0x11185200u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1107ac02; continue; }
  pc = 0x1107abb1; continue;
 }
 0x1107abb1 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11185664u32); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x1acu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1107abe7; continue; }
  pc = 0x1107abc4; continue;
 }
 0x1107abc4 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.and32(cpu.edx, 0x600u32); cpu.edx = v; }
  if cpu.zf { pc = 0x1107abe7; continue; }
  pc = 0x1107abcf; continue;
 }
 0x1107abcf => {
  { cpu.sub32(cpu.edx, 0x600u32); }
  if cpu.zf { pc = 0x1107abe7; continue; }
  pc = 0x1107abd7; continue;
 }
 0x1107abd7 => {
  { let v: u32 = cpu.r32(0x5eu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x1cu32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0xd4u32.wrapping_add(cpu.ecx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), (cpu.eax as u8)); }
  if !cpu.zf { pc = 0x1107ac02; continue; }
  pc = 0x1107abe7; continue;
 }
 0x1107abe7 => {
  { let v: u32 = cpu.r32(0x260u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1107ac02; continue; }
  pc = 0x1107abf1; continue;
 }
 0x1107abf1 => {
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1107ac02; continue; }
  pc = 0x1107abfb; continue;
 }
 0x1107abfb => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x1107ac02); f_11033870(cpu);
  pc = 0x1107ac02; continue;
 }
 0x1107ac02 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1108a940(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1108a940); }
 let mut pc: u32 = 0x1108a940;
 loop { match pc {
 0x1108a940 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = 0x464u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  cpu.push(0x1108a951); f_11090f10(cpu);
  { let v: u32 = 0x49au32.wrapping_add(cpu.esi); cpu.ecx = v; }
  cpu.push(0x1108a95c); f_11091be0(cpu);
  { let v = cpu.rf32(0x21cu32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x11175164u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if !cpu.zf { pc = 0x1108a9da; continue; }
  pc = 0x1108a96f; continue;
 }
 0x1108a96f => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v = cpu.rf32(0x21cu32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x1cu32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x21cu32.wrapping_add(cpu.esi), v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x11175164u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x1108a9da; continue; }
  pc = 0x1108a990; continue;
 }
 0x1108a990 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_add(0x8u32); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x14u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x18u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.edx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x1a4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1fcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x10u32.wrapping_add(cpu.edx)); cpu.push(0x1108a9da); cpu.call(t);
  pc = 0x1108a9da; continue;
 }
 0x1108a9da => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11097a94(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11097a94); }
 let mut pc: u32 = 0x11097a94;
 loop { match pc {
 0x11097a94 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x2u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.add8((cpu.eax as u8), 0x3u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  f_11097ac0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109b974(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109b974); }
 let mut pc: u32 = 0x1109b974;
 loop { match pc {
 0x1109b974 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x2u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.add8((cpu.eax as u8), 0x3u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  f_1109b9a0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109eb40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109eb40); }
 let mut pc: u32 = 0x1109eb40;
 loop { match pc {
 0x1109eb40 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x2u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.add8((cpu.eax as u8), 0x3u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let a = cpu.ebx; let b = cpu.eax; { let v: u32 = b; cpu.ebx = v; } { let v: u32 = a; cpu.eax = v; } }
  cpu.unimplemented(0x1109eb61, "Out");
  { let v: u32 = cpu.adc32(cpu.r32(0xffffffe7u32.wrapping_add(cpu.esi)), cpu.edi); cpu.w32(0xffffffe7u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.or32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x221109e7u32; cpu.edi = v; }
  pc = 0x1109eb78; continue;
 }
 0x1109eb78 => {
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  f_1109eb80(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109eb60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109eb60); }
 let mut pc: u32 = 0x1109eb60;
 loop { match pc {
 0x1109eb60 => {
  { let a = cpu.ebx; let b = cpu.eax; { let v: u32 = b; cpu.ebx = v; } { let v: u32 = a; cpu.eax = v; } }
  cpu.unimplemented(0x1109eb61, "Out");
  { let v: u32 = cpu.adc32(cpu.r32(0xffffffe7u32.wrapping_add(cpu.esi)), cpu.edi); cpu.w32(0xffffffe7u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.or32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x221109e7u32; cpu.edi = v; }
  pc = 0x1109eb78; continue;
 }
 0x1109eb78 => {
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  f_1109eb80(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a0c5c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a0c5c); }
 let mut pc: u32 = 0x110a0c5c;
 loop { match pc {
 0x110a0c5c => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x2u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.add8((cpu.eax as u8), 0x3u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  {  }
  {  }
  {  }
  {  }
  f_110a0c80(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a9300(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a9300); }
 let mut pc: u32 = 0x110a9300;
 loop { match pc {
 0x110a9300 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x2u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.add8((cpu.eax as u8), 0x3u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  f_110a9320(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110b07d4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110b07d4); }
 let mut pc: u32 = 0x110b07d4;
 loop { match pc {
 0x110b07d4 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { cpu.push(0x2b); }
  { let v: u8 = (cpu.eax as u8).wrapping_add(cpu.r8(0x0u32.wrapping_add(cpu.esi))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.esi))); cpu.eax = v; }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x6u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { let v: u32 = cpu.eax.wrapping_add(0x90909090u32); cpu.eax = v; }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.sub32(cpu.eax, 0x1fu32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x110b08bd; continue; }
  pc = 0x110b081a; continue;
 }
 0x110b081a => {
  { let v: u32 = cpu.xor32(cpu.ecx, cpu.ecx); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x110b08e0u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  pc = cpu.r32(0x110b08c4u32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x110b0829 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110b0830); f_110c62c0(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110b0835 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110b083c); f_110c70a0(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110b0841 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x29cu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x110b0855); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110b085a => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x29cu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.push(0x110b086d); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110b0872 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110b087c); f_110c51d0(cpu);
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0xdu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x110b088b); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u8 = cpu.r8(0xbu32.wrapping_add(cpu.esp)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.shl32(cpu.eax, 8u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx | cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1117f5acu32); cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110b08ab => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.edx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x194u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  let t = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.push(0x110b08bd); cpu.call(t);
  pc = 0x110b08bd; continue;
 }
 0x110b08bd => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110b0800(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110b0800); }
 let mut pc: u32 = 0x110b0800;
 loop { match pc {
 0x110b0800 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.sub32(cpu.eax, 0x1fu32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x110b08bd; continue; }
  pc = 0x110b081a; continue;
 }
 0x110b081a => {
  { let v: u32 = cpu.xor32(cpu.ecx, cpu.ecx); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x110b08e0u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  pc = cpu.r32(0x110b08c4u32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x110b0829 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110b0830); f_110c62c0(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110b0835 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110b083c); f_110c70a0(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110b0841 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x29cu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x110b0855); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110b085a => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x29cu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.push(0x110b086d); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110b0872 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110b087c); f_110c51d0(cpu);
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0xdu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x110b088b); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u8 = cpu.r8(0xbu32.wrapping_add(cpu.esp)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.shl32(cpu.eax, 8u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx | cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1117f5acu32); cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110b08ab => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.edx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x194u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  let t = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.push(0x110b08bd); cpu.call(t);
  pc = 0x110b08bd; continue;
 }
 0x110b08bd => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110b3e80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110b3e80); }
 let mut pc: u32 = 0x110b3e80;
 loop { match pc {
 0x110b3e80 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { cpu.push(0x2b); }
  { let v: u8 = (cpu.eax as u8).wrapping_add(cpu.r8(0x0u32.wrapping_add(cpu.esi))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.esi))); cpu.eax = v; }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x6u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { let v: u32 = cpu.add32(cpu.eax, 0x6aec8b55u32); cpu.eax = v; }
  pc = cpu.r32(0x11u32.wrapping_add(cpu.eax)); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110b9870(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110b9870); }
 let mut pc: u32 = 0x110b9870;
 loop { match pc {
 0x110b9870 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { cpu.push(0x2b); }
  { let v: u8 = (cpu.eax as u8).wrapping_add(cpu.r8(0x0u32.wrapping_add(cpu.esi))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.esi))); cpu.eax = v; }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x6u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { let v: u32 = cpu.add32(cpu.eax, 0x2768ff6au32); cpu.eax = v; }
  { let v: u8 = cpu.sbb8((cpu.edx as u8), cpu.r8(0x0u32.wrapping_add(cpu.edi))); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.adc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), cpu.esp); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x64u32.wrapping_add(cpu.eax)).wrapping_add((cpu.edx as u8)); cpu.w8(0x64u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32, v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x2a0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x110b98cc; continue; }
  pc = 0x110b98c0; continue;
 }
 0x110b98c0 => {
  { let v: u32 = cpu.r32(0x29cu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.ecx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & 0x1u32; cpu.edx = v; }
  pc = 0x110b98cc; continue;
 }
 0x110b98cc => {
  { let v: u32 = cpu.r32(0x29cu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x110b98de; continue; }
  pc = 0x110b98d6; continue;
 }
 0x110b98d6 => {
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x110b98de; continue; }
  pc = 0x110b98da; continue;
 }
 0x110b98da => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x110b98e3; continue;
 }
 0x110b98de => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x110b98e3; continue;
 }
 0x110b98e3 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110b98f0); f_110c51d0(cpu);
  { let v: u32 = cpu.esi; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = 0x0u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110b992f; continue; }
  pc = 0x110b9900; continue;
 }
 0x110b9900 => {
  { let v: u32 = 0x3au32.wrapping_add(cpu.esi); cpu.ecx = v; }
  cpu.push(0x110b9908); f_11052c40(cpu);
  { let v: u32 = 0x42u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u8 = 0x2u8; cpu.w8(0x14u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110b9915); f_1101d4f0(cpu);
  { let v: u32 = 0x3f800000u32; cpu.w32(0x186u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x18au32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x111759e4u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x110b992f; continue;
 }
 0x110b992f => {
  { let v: u32 = 0x3f800000u32; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax | 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x186u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x17au32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x17eu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x182u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x18au32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110b9d48(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110b9d48); }
 let mut pc: u32 = 0x110b9d48;
 loop { match pc {
 0x110b9d48 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1))).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x2u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x3u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.eax)), 0x1006u16); }
  if cpu.zf { pc = 0x110b9d8b; continue; }
  pc = 0x110b9d80; continue;
 }
 0x110b9d80 => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110b9d86); f_110d5a70(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110b9d8b => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x1acu32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110b9dc8; continue; }
  pc = 0x110b9d9d; continue;
 }
 0x110b9d9d => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, 0x600u32); cpu.eax = v; }
  if cpu.zf { pc = 0x110b9dc8; continue; }
  pc = 0x110b9da7; continue;
 }
 0x110b9da7 => {
  { cpu.sub32(cpu.eax, 0x600u32); }
  if cpu.zf { pc = 0x110b9dc8; continue; }
  pc = 0x110b9dae; continue;
 }
 0x110b9dae => {
  { let v: u32 = cpu.r32(0x5eu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u8 = cpu.r8(0xd4u32.wrapping_add(cpu.edx)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x1cu32.wrapping_add(cpu.eax)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), (cpu.ebx as u8)); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  if cpu.zf { pc = 0x110b9dc8; continue; }
  pc = 0x110b9dc0; continue;
 }
 0x110b9dc0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110b9dc8); f_110d5f50(cpu);
  pc = 0x110b9dc8; continue;
 }
 0x110b9dc8 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110b9d70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110b9d70); }
 let mut pc: u32 = 0x110b9d70;
 loop { match pc {
 0x110b9d70 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.eax)), 0x1006u16); }
  if cpu.zf { pc = 0x110b9d8b; continue; }
  pc = 0x110b9d80; continue;
 }
 0x110b9d80 => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110b9d86); f_110d5a70(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110b9d8b => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x1acu32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110b9dc8; continue; }
  pc = 0x110b9d9d; continue;
 }
 0x110b9d9d => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, 0x600u32); cpu.eax = v; }
  if cpu.zf { pc = 0x110b9dc8; continue; }
  pc = 0x110b9da7; continue;
 }
 0x110b9da7 => {
  { cpu.sub32(cpu.eax, 0x600u32); }
  if cpu.zf { pc = 0x110b9dc8; continue; }
  pc = 0x110b9dae; continue;
 }
 0x110b9dae => {
  { let v: u32 = cpu.r32(0x5eu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u8 = cpu.r8(0xd4u32.wrapping_add(cpu.edx)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x1cu32.wrapping_add(cpu.eax)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), (cpu.ebx as u8)); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  if cpu.zf { pc = 0x110b9dc8; continue; }
  pc = 0x110b9dc0; continue;
 }
 0x110b9dc0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110b9dc8); f_110d5f50(cpu);
  pc = 0x110b9dc8; continue;
 }
 0x110b9dc8 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ba514(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ba514); }
 let mut pc: u32 = 0x110ba514;
 loop { match pc {
 0x110ba514 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.eax.wrapping_add(0x5050502u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x5050505u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x5030505u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x5050505u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x5050505u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4050505u32); cpu.eax = v; }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x1acu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x110ba57d; continue; }
  pc = 0x110ba555; continue;
 }
 0x110ba555 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u8 = cpu.r8(0x18u32.wrapping_add(cpu.ecx)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0xd6u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.edx, 16u32); cpu.edx = v; }
  { cpu.sub8((cpu.edx as u8), (cpu.ebx as u8)); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  if cpu.zf { pc = 0x110ba57d; continue; }
  pc = 0x110ba56a; continue;
 }
 0x110ba56a => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ecx | 0x400000u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110ba57d => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_add(0xa4u32); cpu.eax = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0xau32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x110ba593); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0xa4u32); cpu.eax = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x9u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x110ba5aa); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xau32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v: u16 = 0x1005u16; cpu.w16(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0xeu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x1b4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = 0xfffffffbu32; cpu.push(v); }
  { let v = 0xfffffffeu32; cpu.push(v); }
  { let v = 0x7u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = 0xau32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x110ba5e3); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ba540(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ba540); }
 let mut pc: u32 = 0x110ba540;
 loop { match pc {
 0x110ba540 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x1acu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x110ba57d; continue; }
  pc = 0x110ba555; continue;
 }
 0x110ba555 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u8 = cpu.r8(0x18u32.wrapping_add(cpu.ecx)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0xd6u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.edx, 16u32); cpu.edx = v; }
  { cpu.sub8((cpu.edx as u8), (cpu.ebx as u8)); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  if cpu.zf { pc = 0x110ba57d; continue; }
  pc = 0x110ba56a; continue;
 }
 0x110ba56a => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ecx | 0x400000u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110ba57d => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_add(0xa4u32); cpu.eax = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0xau32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x110ba593); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0xa4u32); cpu.eax = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x9u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x110ba5aa); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xau32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v: u16 = 0x1005u16; cpu.w16(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0xeu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x1b4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = 0xfffffffbu32; cpu.push(v); }
  { let v = 0xfffffffeu32; cpu.push(v); }
  { let v = 0x7u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = 0xau32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x110ba5e3); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110bac38(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110bac38); }
 let mut pc: u32 = 0x110bac38;
 loop { match pc {
 0x110bac38 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x2u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.add8((cpu.eax as u8), 0x3u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  f_110bac60(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110bd2c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110bd2c0); }
 let mut pc: u32 = 0x110bd2c0;
 loop { match pc {
 0x110bd2c0 => {
  { let v: u8 = cpu.adc8((cpu.eax as u8), 0xbu8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.adc32(cpu.r32(0x35110bd1u32), cpu.edi); cpu.w32(0x35110bd1u32, v); }
  { let v: u8 = cpu.ror8(cpu.r8(0x0u32.wrapping_add(cpu.ebx)), (cpu.ecx & 0xff)); cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.adc32(cpu.r32(0x83110bd2u32.wrapping_add(cpu.ebx)), cpu.eax); cpu.w32(0x83110bd2u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = cpu.ror8(cpu.r8(0x0u32.wrapping_add(cpu.ebx)), (cpu.ecx & 0xff)); cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.adc32(cpu.r32(0x83110bd2u32.wrapping_add(cpu.ebx)), cpu.eax); cpu.w32(0x83110bd2u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = cpu.ror8(cpu.r8(0x0u32.wrapping_add(cpu.ebx)), (cpu.ecx & 0xff)); cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.adc32(cpu.r32(0x0u32.wrapping_add(cpu.ebx)), cpu.ebp); cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ror32(cpu.r32(0x0u32.wrapping_add(cpu.ebx)), 1u32); cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.adc32(cpu.r32(0xffffffffu32.wrapping_add(cpu.edx)), cpu.ebp); cpu.w32(0xffffffffu32.wrapping_add(cpu.edx), v); }
  { let v = 0x11171c5au32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { cpu.sub32(cpu.esi, cpu.ebp); }
  { let v: u32 = cpu.ebp; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110bd315; continue; }
  pc = 0x110bd310; continue;
 }
 0x110bd310 => {
  cpu.push(0x110bd315); f_110b6ad0(cpu);
  pc = 0x110bd315; continue;
 }
 0x110bd315 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u16 = (cpu.ebp as u16); cpu.w16(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0xeu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x12u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = (cpu.ebp as u16); cpu.w16(0x16u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x18u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.esi, cpu.ebp); }
  { let v: u32 = 0x1u32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110bd35d; continue; }
  pc = 0x110bd343; continue;
 }
 0x110bd343 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110bd34a); f_110b6ad0(cpu);
  { let v: u32 = 0x2cu32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u8 = 0x2u8; cpu.w8(0x20u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110bd357); f_11052c40(cpu);
  { let v: u32 = 0x111758bcu32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x110bd35d; continue;
 }
 0x110bd35d => {
  { let v: u32 = 0x2cu32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x6cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x70u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x74u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x78u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x7cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x88u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x80u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x24u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x3f666666u32; cpu.eax = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x60u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x64u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x68u32.wrapping_add(cpu.esi), v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x54u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x58u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x5cu32.wrapping_add(cpu.esi), v); }
  cpu.push(0x110bd3ab); f_11001d90(cpu);
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110bd3b2); f_1102ac80(cpu);
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = 0x30u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  cpu.push(0x110bd3bd); f_11001d90(cpu);
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x84u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.edi); cpu.ecx = v; }
  cpu.push(0x110bd3cf); f_11003ad0(cpu);
  { cpu.sub32(cpu.eax, cpu.ebp); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  if cpu.zf { pc = 0x110bd4cb; continue; }
  pc = 0x110bd3da; continue;
 }
 0x110bd3da => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and8((cpu.ecx as u8), 0x1u8); }
  if cpu.zf { pc = 0x110bd4cb; continue; }
  pc = 0x110bd3e6; continue;
 }
 0x110bd3e6 => {
  { cpu.and32(cpu.ecx, 0x80000000u32); }
  if !cpu.zf { pc = 0x110bd4cb; continue; }
  pc = 0x110bd3f2; continue;
 }
 0x110bd3f2 => {
  { let v: u32 = cpu.r32(0xeu32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x28u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xc4u32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.ebp); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110bd4e9; continue; }
  pc = 0x110bd408; continue;
 }
 0x110bd408 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xbcu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  pc = 0x110bd41b; continue;
 }
 0x110bd41b => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffau32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(2))); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.ebp); }
  if cpu.zf { pc = 0x110bd435; continue; }
  pc = 0x110bd42f; continue;
 }
 0x110bd42f => {
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.edx)), 0xdu16); }
  if cpu.zf { pc = 0x110bd442; continue; }
  pc = 0x110bd435; continue;
 }
 0x110bd435 => {
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x2u32); cpu.ecx = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if (cpu.sf != cpu.of) { pc = 0x110bd41b; continue; }
  pc = 0x110bd43d; continue;
 }
 0x110bd43d => {
  pc = 0x110bd4e9; continue;
 }
 0x110bd442 => {
  { cpu.sub32(cpu.r32(0xa8u32.wrapping_add(cpu.edx)), 0x110bd000u32); }
  if !cpu.zf { pc = 0x110bd4e2; continue; }
  pc = 0x110bd452; continue;
 }
 0x110bd452 => {
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.edx)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebp); }
  if cpu.zf { pc = 0x110bd4cb; continue; }
  pc = 0x110bd45c; continue;
 }
 0x110bd45c => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x1acu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebp); }
  if cpu.zf { pc = 0x110bd491; continue; }
  pc = 0x110bd46c; continue;
 }
 0x110bd46c => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, 0x600u32); cpu.eax = v; }
  if cpu.zf { pc = 0x110bd491; continue; }
  pc = 0x110bd47a; continue;
 }
 0x110bd47a => {
  { cpu.sub32(cpu.eax, 0x600u32); }
  if cpu.zf { pc = 0x110bd491; continue; }
  pc = 0x110bd481; continue;
 }
 0x110bd481 => {
  { let v: u32 = cpu.r32(0x5eu32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x1cu32.wrapping_add(cpu.ecx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0xd4u32.wrapping_add(cpu.edi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x110bd4cb; continue; }
  pc = 0x110bd491; continue;
 }
 0x110bd491 => {
  { cpu.sub32(cpu.r32(0xeu32.wrapping_add(cpu.esi)), 0x1u32); }
  if cpu.zf { pc = 0x110bd4cb; continue; }
  pc = 0x110bd497; continue;
 }
 0x110bd497 => {
  { let v = cpu.rf32(0x88u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x11175164u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x110bd4cb; continue; }
  pc = 0x110bd4aa; continue;
 }
 0x110bd4aa => {
  { let v = 0xfffffffbu32; cpu.push(v); }
  { let v: u16 = 0x1083u16; cpu.w16(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x1b4u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v = 0xfffffffeu32; cpu.push(v); }
  { let v = 0x7u32; cpu.push(v); }
  { let v: u32 = 0x34u32.wrapping_add(cpu.esp); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.push(0x110bd4cb); cpu.call(t);
  pc = 0x110bd4cb; continue;
 }
 0x110bd4cb => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x110bd4cd; continue;
 }
 0x110bd4cd => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 0x110bd4e2 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)) | 0x80000000u32; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  pc = 0x110bd4e9; continue;
 }
 0x110bd4e9 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x1acu32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebp); }
  if cpu.zf { pc = 0x110bd51e; continue; }
  pc = 0x110bd4fd; continue;
 }
 0x110bd4fd => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, 0x600u32); cpu.eax = v; }
  if cpu.zf { pc = 0x110bd51e; continue; }
  pc = 0x110bd507; continue;
 }
 0x110bd507 => {
  { cpu.sub32(cpu.eax, 0x600u32); }
  if cpu.zf { pc = 0x110bd51e; continue; }
  pc = 0x110bd50e; continue;
 }
 0x110bd50e => {
  { let v: u32 = cpu.r32(0x5eu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x1cu32.wrapping_add(cpu.edx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0xd4u32.wrapping_add(cpu.ebx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), (cpu.edx as u8)); }
  if !cpu.zf { pc = 0x110bd54d; continue; }
  pc = 0x110bd51e; continue;
 }
 0x110bd51e => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebp); }
  if cpu.zf { pc = 0x110bd5a2; continue; }
  pc = 0x110bd525; continue;
 }
 0x110bd525 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, 0x600u32); cpu.eax = v; }
  if cpu.zf { pc = 0x110bd54d; continue; }
  pc = 0x110bd52f; continue;
 }
 0x110bd52f => {
  { cpu.sub32(cpu.eax, 0x600u32); }
  if cpu.zf { pc = 0x110bd54d; continue; }
  pc = 0x110bd536; continue;
 }
 0x110bd536 => {
  { let v: u32 = cpu.r32(0x5eu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x1cu32.wrapping_add(cpu.eax)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), cpu.r8(0xd4u32.wrapping_add(cpu.edx))); }
  if cpu.zf { pc = 0x110bd54d; continue; }
  pc = 0x110bd544; continue;
 }
 0x110bd544 => {
  { let v: u32 = 0x1u32; cpu.w32(0xeu32.wrapping_add(cpu.esi), v); }
  pc = 0x110bd5a2; continue;
 }
 0x110bd54d => {
  { cpu.sub32(cpu.ecx, cpu.ebp); }
  if cpu.zf { pc = 0x110bd5a2; continue; }
  pc = 0x110bd551; continue;
 }
 0x110bd551 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, 0x600u32); cpu.eax = v; }
  if cpu.zf { pc = 0x110bd5a2; continue; }
  pc = 0x110bd55b; continue;
 }
 0x110bd55b => {
  { cpu.sub32(cpu.eax, 0x600u32); }
  if cpu.zf { pc = 0x110bd5a2; continue; }
  pc = 0x110bd562; continue;
 }
 0x110bd562 => {
  { let v: u32 = cpu.r32(0x5eu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x1cu32.wrapping_add(cpu.edx)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0xd4u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ebx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x110bd59e; continue; }
  pc = 0x110bd576; continue;
 }
 0x110bd576 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, 0x600u32); cpu.eax = v; }
  if cpu.zf { pc = 0x110bd592; continue; }
  pc = 0x110bd583; continue;
 }
 0x110bd583 => {
  { cpu.sub32(cpu.eax, 0x600u32); }
  if cpu.zf { pc = 0x110bd592; continue; }
  pc = 0x110bd58a; continue;
 }
 0x110bd58a => {
  { cpu.sub8((cpu.ebx as u8), cpu.r8(0xd4u32.wrapping_add(cpu.edx))); }
  if !cpu.zf { pc = 0x110bd59e; continue; }
  pc = 0x110bd592; continue;
 }
 0x110bd592 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x24u32.wrapping_add(cpu.edx)); cpu.push(0x110bd59e); cpu.call(t);
  pc = 0x110bd59e; continue;
 }
 0x110bd59e => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  pc = 0x110bd5a2; continue;
 }
 0x110bd5a2 => {
  { let v: u16 = cpu.r16(0x16u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebp as u16)); }
  if cpu.zf { pc = 0x110bd5c1; continue; }
  pc = 0x110bd5ae; continue;
 }
 0x110bd5ae => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x78u32); cpu.ecx = v; }
  cpu.push(0x110bd5bd); f_1100ecc0(cpu);
  { let v: u16 = (cpu.ebp as u16); cpu.w16(0x16u32.wrapping_add(cpu.esi), v); }
  pc = 0x110bd5c1; continue;
 }
 0x110bd5c1 => {
  { cpu.sub32(cpu.edi, cpu.ebp); }
  if cpu.zf { pc = 0x110bd5d8; continue; }
  pc = 0x110bd5c5; continue;
 }
 0x110bd5c5 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.edx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x78u32.wrapping_add(cpu.edx); cpu.ecx = v; }
  cpu.push(0x110bd5d4); f_1102baa0(cpu);
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x16u32.wrapping_add(cpu.esi), v); }
  pc = 0x110bd5d8; continue;
 }
 0x110bd5d8 => {
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x2u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  cpu.push(0x110bd5e4); f_11003ad0(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u16 = cpu.r16(0xcu32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebp as u16)); }
  if cpu.zf { pc = 0x110bd602; continue; }
  pc = 0x110bd5ef; continue;
 }
 0x110bd5ef => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x78u32); cpu.ecx = v; }
  cpu.push(0x110bd5fe); f_1100ecc0(cpu);
  { let v: u16 = (cpu.ebp as u16); cpu.w16(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x110bd602; continue;
 }
 0x110bd602 => {
  { cpu.sub32(cpu.edi, cpu.ebp); }
  if cpu.zf { pc = 0x110bd619; continue; }
  pc = 0x110bd606; continue;
 }
 0x110bd606 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.edx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x78u32.wrapping_add(cpu.edx); cpu.ecx = v; }
  cpu.push(0x110bd615); f_1102baa0(cpu);
  { let v: u16 = (cpu.eax as u16); cpu.w16(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x110bd619; continue;
 }
 0x110bd619 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x78u32.wrapping_add(cpu.eax); cpu.edi = v; }
  { let v: u16 = cpu.r16(0xc8u32.wrapping_add(cpu.ecx)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebp as u16)); }
  if cpu.zf { pc = 0x110bd638; continue; }
  pc = 0x110bd630; continue;
 }
 0x110bd630 => {
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  pc = 0x110bd640; continue;
 }
 0x110bd638 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110bd640); f_11028f10(cpu);
  pc = 0x110bd640; continue;
 }
 0x110bd640 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.ecx = v; }
  { let v: u16 = cpu.inc16(cpu.r16(0x4u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(2)))); cpu.w16(0x4u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(2)), v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0xbcu32); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x12u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x110bd661); f_1108ac30(cpu);
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1acu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if cpu.zf { pc = 0x110bd694; continue; }
  pc = 0x110bd671; continue;
 }
 0x110bd671 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x600u32); cpu.ecx = v; }
  if cpu.zf { pc = 0x110bd694; continue; }
  pc = 0x110bd67c; continue;
 }
 0x110bd67c => {
  { cpu.sub32(cpu.ecx, 0x600u32); }
  if cpu.zf { pc = 0x110bd694; continue; }
  pc = 0x110bd684; continue;
 }
 0x110bd684 => {
  { let v: u32 = cpu.r32(0x5eu32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u8 = cpu.r8(0xd4u32.wrapping_add(cpu.ebx)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x1cu32.wrapping_add(cpu.edx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x110bd69e; continue; }
  pc = 0x110bd694; continue;
 }
 0x110bd694 => {
  { let v: u32 = 0x3f800000u32; cpu.w32(0x88u32.wrapping_add(cpu.esi), v); }
  pc = 0x110bd69e; continue;
 }
 0x110bd69e => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x110bd4cd; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110c285c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110c285c); }
 let mut pc: u32 = 0x110c285c;
 loop { match pc {
 0x110c285c => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x2u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.add8((cpu.eax as u8), 0x3u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  {  }
  {  }
  {  }
  {  }
  f_110c2880(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110cba8c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110cba8c); }
 let mut pc: u32 = 0x110cba8c;
 loop { match pc {
 0x110cba8c => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x2u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.add8((cpu.eax as u8), 0x3u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  {  }
  {  }
  {  }
  {  }
  f_110cbab0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ce020(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ce020); }
 let mut pc: u32 = 0x110ce020;
 loop { match pc {
 0x110ce020 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { cpu.push(0x2b); }
  { let v: u8 = (cpu.eax as u8).wrapping_add(cpu.r8(0x0u32.wrapping_add(cpu.esi))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.esi))); cpu.eax = v; }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x6u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { let v: u32 = cpu.eax.wrapping_add(0x424448bu32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110ce04f); f_110c51d0(cpu);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.zf { pc = 0x110ce07a; continue; }
  pc = 0x110ce055; continue;
 }
 0x110ce055 => {
  { let v: u32 = cpu.or32(cpu.ecx, 0xffffffffu32); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xdau32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xe2u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xe6u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x1u32; cpu.w32(0xdeu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x111756e4u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x110ce07a; continue;
 }
 0x110ce07a => {
  { let v: u32 = cpu.eax; cpu.w32(0x17au32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ce694(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ce694); }
 let mut pc: u32 = 0x110ce694;
 loop { match pc {
 0x110ce694 => {
  { cpu.and8(((cpu.ecx >> 8) as u8), ((cpu.eax >> 8) as u8)); }
  { let v: u8 = cpu.or8((cpu.eax as u8), 0x11u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.unimplemented(0x110ce698, "Out");
  { let v: u32 = cpu.adc32(cpu.r32(0xbe110ce4u32.wrapping_add(cpu.ebx)), cpu.esp); cpu.w32(0xbe110ce4u32.wrapping_add(cpu.ebx), v); }
  cpu.unimplemented(0x110ce6a1, "In");
  { let v: u32 = cpu.adc32(cpu.eax, cpu.ebp); cpu.eax = v; }
  cpu.unimplemented(0x110ce6a5, "In");
  { let v: u32 = cpu.adc32(cpu.r32(0xffffffe6u32.wrapping_add(cpu.eax)), cpu.eax); cpu.w32(0xffffffe6u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.or8((cpu.eax as u8), 0x11u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x110ce694; continue; }
  pc = 0x110ce6ae; continue;
 }
 0x110ce6ae => {
  { let v: u8 = (cpu.eax as u8) | 0x11u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { cpu.push(0x2b); }
  { let v: u8 = (cpu.eax as u8).wrapping_add(cpu.r8(0x0u32.wrapping_add(cpu.esi))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.esi))); cpu.eax = v; }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x6u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { let v: u32 = cpu.eax.wrapping_add(0x7c8b5756u32); cpu.eax = v; }
  { let v: u8 = cpu.and8((cpu.eax as u8), 0xcu8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0xau32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.push(0x110ce6e7); cpu.call(t);
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf32(0xe0u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0xbu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x110ce6fe); cpu.call(t);
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf32(0xe4u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0xcu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.push(0x110ce715); cpu.call(t);
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf32(0xe8u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0xdu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x110ce72c); cpu.call(t);
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf32(0xecu32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0xeu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.push(0x110ce743); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xdcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = 0xfu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x110ce75a); cpu.call(t);
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf32(0xf0u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x10u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.push(0x110ce771); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xbcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = 0x11u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x110ce788); cpu.call(t);
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf32(0xf4u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x13u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.push(0x110ce79f); cpu.call(t);
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf32(0xf8u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x14u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x110ce7b6); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xc0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x16u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x110ce7cd); cpu.call(t);
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf32(0xfcu32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v: u32 = 0x18u32; cpu.w32(0xc4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x19u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.push(0x110ce7ee); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xc8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = 0x1au32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x110ce805); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xccu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = 0x3u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x110ce81c); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xd0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = 0x4u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x110ce833); cpu.call(t);
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf32(0x100u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x6u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.push(0x110ce84a); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xd4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x110ce861); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xd8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ce6b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ce6b0); }
 let mut pc: u32 = 0x110ce6b0;
 loop { match pc {
 0x110ce6b0 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { cpu.push(0x2b); }
  { let v: u8 = (cpu.eax as u8).wrapping_add(cpu.r8(0x0u32.wrapping_add(cpu.esi))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.esi))); cpu.eax = v; }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x6u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { let v: u32 = cpu.eax.wrapping_add(0x7c8b5756u32); cpu.eax = v; }
  { let v: u8 = cpu.and8((cpu.eax as u8), 0xcu8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0xau32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.push(0x110ce6e7); cpu.call(t);
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf32(0xe0u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0xbu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x110ce6fe); cpu.call(t);
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf32(0xe4u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0xcu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.push(0x110ce715); cpu.call(t);
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf32(0xe8u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0xdu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x110ce72c); cpu.call(t);
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf32(0xecu32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0xeu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.push(0x110ce743); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xdcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = 0xfu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x110ce75a); cpu.call(t);
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf32(0xf0u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x10u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.push(0x110ce771); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xbcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = 0x11u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x110ce788); cpu.call(t);
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf32(0xf4u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x13u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.push(0x110ce79f); cpu.call(t);
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf32(0xf8u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x14u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x110ce7b6); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xc0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x16u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x110ce7cd); cpu.call(t);
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf32(0xfcu32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v: u32 = 0x18u32; cpu.w32(0xc4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x19u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.push(0x110ce7ee); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xc8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = 0x1au32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x110ce805); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xccu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = 0x3u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x110ce81c); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xd0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = 0x4u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x110ce833); cpu.call(t);
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf32(0x100u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x6u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.push(0x110ce84a); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xd4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x110ce861); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xd8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110cf2e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110cf2e0); }
 let mut pc: u32 = 0x110cf2e0;
 loop { match pc {
 0x110cf2e0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x40u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xb8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x8u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110cf304); f_11001d50(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110cf30e); f_11001d70(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x104u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x108u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x10cu32.wrapping_add(cpu.esi), v); }
  { let v = cpu.rf32(0xe8u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1117518cu32); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0xe0u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.rf32(0x58u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x54u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x54u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x3cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  cpu.push(0x110cf36b); f_11001d50(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110cf375); f_11001d70(cpu);
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1117518cu32); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1117518cu32); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1117518cu32); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x48u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x110cf3a8); f_11001d50(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110cf3b2); f_11001d70(cpu);
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x38u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  cpu.push(0x110cf3bf); f_11001d70(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x46f00000u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.edi); cpu.ecx = v; }
  cpu.push(0x110cf3d5); f_11001d90(cpu);
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110cf3dc); f_1102ac80(cpu);
  { let v = 0x3f800000u32; cpu.push(v); }
  { let v = 0x3f800000u32; cpu.push(v); }
  { let v = 0x3f800000u32; cpu.push(v); }
  { let v: u32 = 0x2cu32.wrapping_add(cpu.esi); cpu.ecx = v; }
  cpu.push(0x110cf3f3); f_11001d90(cpu);
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.edi)); cpu.fpush(v); }
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.edi)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(2); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(3); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(3); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(4); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.rf32(0x111767fcu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  if cpu.zf { pc = 0x110cf42e; continue; }
  pc = 0x110cf421; continue;
 }
 0x110cf421 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110cf42e); f_11001d90(cpu);
  pc = 0x110cf42e; continue;
 }
 0x110cf42e => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x54u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x50u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x50u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x58u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x54u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x48u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0) * cpu.rf32(0x58u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x110cf483); f_11001d50(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110cf48d); f_11001d70(cpu);
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.st(0) - cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x48u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x110cf4d2); f_11001d50(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110cf4dc); f_11001d70(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xacu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xb0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xb4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xb8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_add(0xa4u32); cpu.eax = v; }
  { let v = 0x12u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x110cf512); cpu.call(t);
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x11176420u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if cpu.zf { pc = 0x110cf54b; continue; }
  pc = 0x110cf521; continue;
 }
 0x110cf521 => {
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110cf52d); f_11001d70(cpu);
  { let v: u32 = 0x0u32; cpu.w32(0xacu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x0u32; cpu.w32(0xb0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x0u32; cpu.w32(0xb4u32.wrapping_add(cpu.esi), v); }
  pc = 0x110cf54b; continue;
 }
 0x110cf54b => {
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.edi)); cpu.fpush(v); }
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.edi)); cpu.fpush(v); }
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.edi)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(2); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(3); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(3); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(4); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1117516cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  if cpu.zf { pc = 0x110cf58a; continue; }
  pc = 0x110cf576; continue;
 }
 0x110cf576 => {
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edi), v); }
  pc = 0x110cf58a; continue;
 }
 0x110cf58a => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x40u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110d52b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110d52b0); }
 let mut pc: u32 = 0x110d52b0;
 loop { match pc {
 0x110d52b0 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x29cu32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x2a0u32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110d52da; continue; }
  pc = 0x110d52cc; continue;
 }
 0x110d52cc => {
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.esi)), 0xcu16); }
  if !cpu.zf { pc = 0x110d52da; continue; }
  pc = 0x110d52d2; continue;
 }
 0x110d52d2 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0xau32); cpu.esi = v; }
  { let v: u32 = cpu.ebx.wrapping_sub(0xau32); cpu.ebx = v; }
  pc = 0x110d52da; continue;
 }
 0x110d52da => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x20u32.wrapping_add(cpu.edx)); cpu.push(0x110d52e7); cpu.call(t);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x110d52f4; continue; }
  pc = 0x110d52ec; continue;
 }
 0x110d52ec => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110d52f4 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x110d5301; continue; }
  pc = 0x110d52f8; continue;
 }
 0x110d52f8 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  let t = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.push(0x110d5301); cpu.call(t);
  pc = 0x110d5301; continue;
 }
 0x110d5301 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110d55e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110d55e0); }
 let mut pc: u32 = 0x110d55e0;
 loop { match pc {
 0x110d55e0 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  let t = cpu.r32(0x14u32.wrapping_add(cpu.eax)); cpu.push(0x110d55e8); cpu.call(t);
  { let v: u32 = 0x4u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  cpu.push(0x110d55f0); f_110d8690(cpu);
  { let v = cpu.rf32(0x28u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x11175164u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if !cpu.zf { pc = 0x110d5623; continue; }
  pc = 0x110d5600; continue;
 }
 0x110d5600 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v = cpu.rf32(0x28u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x1cu32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x28u32.wrapping_add(cpu.esi), v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x11175164u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if cpu.zf { pc = 0x110d5623; continue; }
  pc = 0x110d561c; continue;
 }
 0x110d561c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x2cu32.wrapping_add(cpu.edx)); cpu.push(0x110d5623); cpu.call(t);
  pc = 0x110d5623; continue;
 }
 0x110d5623 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110d7e28(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110d7e28); }
 let mut pc: u32 = 0x110d7e28;
 loop { match pc {
 0x110d7e28 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x2u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x3u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.sub32(cpu.eax, 0xfu32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x110d7f42; continue; }
  pc = 0x110d7e6a; continue;
 }
 0x110d7e6a => {
  { let v: u32 = cpu.xor32(cpu.ecx, cpu.ecx); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x110d7f5cu32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  pc = cpu.r32(0x110d7f48u32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x110d7e79 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110d7e80); f_110d80b0(cpu);
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110d7e87); f_110d8690(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110d7e8c => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x29cu32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.ecx)), 0x1001u16); }
  if !cpu.zf { pc = 0x110d7f42; continue; }
  pc = 0x110d7ea6; continue;
 }
 0x110d7ea6 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110d7ead); f_110d86c0(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110d7eb2 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110d7eba); f_110d8380(cpu);
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x2a0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x110d7eea; continue; }
  pc = 0x110d7ec9; continue;
 }
 0x110d7ec9 => {
  { let v: u32 = cpu.r32(0x29cu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x110d7eda; continue; }
  pc = 0x110d7ed3; continue;
 }
 0x110d7ed3 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110d7eda); f_110d8430(cpu);
  pc = 0x110d7eda; continue;
 }
 0x110d7eda => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  cpu.push(0x110d7ee8); f_110d81f0(cpu);
  pc = 0x110d7f06; continue;
 }
 0x110d7eea => {
  { let v: u32 = cpu.r32(0x29cu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110d7efa; continue; }
  pc = 0x110d7ef4; continue;
 }
 0x110d7ef4 => {
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.eax)), 0xcu16); }
  if cpu.zf { pc = 0x110d7f00; continue; }
  pc = 0x110d7efa; continue;
 }
 0x110d7efa => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110d7f00 => {
  { let v: u32 = cpu.r32(0x2u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  pc = 0x110d7f06; continue;
 }
 0x110d7f06 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110d7f0d); f_110d7f70(cpu);
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x194u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  let t = cpu.r32(0x14u32.wrapping_add(cpu.edx)); cpu.push(0x110d7f1e); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110d7f23 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x194u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  let t = cpu.r32(0x18u32.wrapping_add(cpu.edx)); cpu.push(0x110d7f34); cpu.call(t);
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110d7f42; continue; }
  pc = 0x110d7f3b; continue;
 }
 0x110d7f3b => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110d7f42); f_110d8180(cpu);
  pc = 0x110d7f42; continue;
 }
 0x110d7f42 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110d7e50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110d7e50); }
 let mut pc: u32 = 0x110d7e50;
 loop { match pc {
 0x110d7e50 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.sub32(cpu.eax, 0xfu32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x110d7f42; continue; }
  pc = 0x110d7e6a; continue;
 }
 0x110d7e6a => {
  { let v: u32 = cpu.xor32(cpu.ecx, cpu.ecx); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x110d7f5cu32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  pc = cpu.r32(0x110d7f48u32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x110d7e79 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110d7e80); f_110d80b0(cpu);
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110d7e87); f_110d8690(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110d7e8c => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x29cu32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.ecx)), 0x1001u16); }
  if !cpu.zf { pc = 0x110d7f42; continue; }
  pc = 0x110d7ea6; continue;
 }
 0x110d7ea6 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110d7ead); f_110d86c0(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110d7eb2 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110d7eba); f_110d8380(cpu);
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x2a0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x110d7eea; continue; }
  pc = 0x110d7ec9; continue;
 }
 0x110d7ec9 => {
  { let v: u32 = cpu.r32(0x29cu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x110d7eda; continue; }
  pc = 0x110d7ed3; continue;
 }
 0x110d7ed3 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110d7eda); f_110d8430(cpu);
  pc = 0x110d7eda; continue;
 }
 0x110d7eda => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  cpu.push(0x110d7ee8); f_110d81f0(cpu);
  pc = 0x110d7f06; continue;
 }
 0x110d7eea => {
  { let v: u32 = cpu.r32(0x29cu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110d7efa; continue; }
  pc = 0x110d7ef4; continue;
 }
 0x110d7ef4 => {
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.eax)), 0xcu16); }
  if cpu.zf { pc = 0x110d7f00; continue; }
  pc = 0x110d7efa; continue;
 }
 0x110d7efa => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110d7f00 => {
  { let v: u32 = cpu.r32(0x2u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  pc = 0x110d7f06; continue;
 }
 0x110d7f06 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110d7f0d); f_110d7f70(cpu);
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x194u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  let t = cpu.r32(0x14u32.wrapping_add(cpu.edx)); cpu.push(0x110d7f1e); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110d7f23 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x194u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  let t = cpu.r32(0x18u32.wrapping_add(cpu.edx)); cpu.push(0x110d7f34); cpu.call(t);
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110d7f42; continue; }
  pc = 0x110d7f3b; continue;
 }
 0x110d7f3b => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110d7f42); f_110d8180(cpu);
  pc = 0x110d7f42; continue;
 }
 0x110d7f42 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110d9d00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110d9d00); }
 let mut pc: u32 = 0x110d9d00;
 loop { match pc {
 0x110d9d00 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110d9d14); f_110d5d10(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x110d9d8d; continue; }
  pc = 0x110d9d19; continue;
 }
 0x110d9d19 => {
  { let v: u16 = 0x0u16; cpu.w16(0x60u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x9u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.push(0x110d9d2e); cpu.call(t);
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x0u32); }
  if !cpu.zf { pc = 0x110d9d3b; continue; }
  pc = 0x110d9d33; continue;
 }
 0x110d9d33 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) & 0xfeu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  pc = 0x110d9d3b; continue;
 }
 0x110d9d3b => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x110d9d47; continue; }
  pc = 0x110d9d3f; continue;
 }
 0x110d9d3f => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 0x110d9d47 => {
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0xau32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x110d9d56); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5cu32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1acu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110d9d7e; continue; }
  pc = 0x110d9d6e; continue;
 }
 0x110d9d6e => {
  { let v: u32 = cpu.r32(0xd6u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x18u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.shr32(cpu.edx, 16u32); cpu.edx = v; }
  { cpu.sub8((cpu.edx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x110d9d85; continue; }
  pc = 0x110d9d7e; continue;
 }
 0x110d9d7e => {
  { let v: u32 = 0x3f800000u32; cpu.w32(0x28u32.wrapping_add(cpu.edi), v); }
  pc = 0x110d9d85; continue;
 }
 0x110d9d85 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 0x110d9d8d => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111002d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111002d0); }
 let mut pc: u32 = 0x111002d0;
 loop { match pc {
 0x111002d0 => {
  { let v: u32 = cpu.r32(0x39au32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x111002ff; continue; }
  pc = 0x111002da; continue;
 }
 0x111002da => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x260u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.w32(0xacu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x39au32.wrapping_add(cpu.ecx), v); }
  pc = 0x111002ff; continue;
 }
 0x111002ff => {
  f_1111cae0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11108600(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11108600); }
 let mut pc: u32 = 0x11108600;
 loop { match pc {
 0x11108600 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x11108608); f_1111cae0(cpu);
  { let v: u32 = cpu.r32(0x1dcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_add(0xa4u32); cpu.eax = v; }
  { let v = 0x80u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x11108623); cpu.call(t);
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x0u32); }
  if cpu.zf { pc = 0x111086c3; continue; }
  pc = 0x1110862c; continue;
 }
 0x1110862c => {
  { let v: u32 = cpu.r32(0x1dcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_add(0xa4u32); cpu.eax = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x85u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x11108648); cpu.call(t);
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x11175fe8u32); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x1dcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x3d4ccccdu32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x38eu32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x1110866f); f_11090c00(cpu);
  { let v: u32 = cpu.r32(0x1dcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x80u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x98u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xa8u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x11185664u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(8))); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1a8u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x111086a8); cpu.call(t);
  { let v = cpu.st(0) + cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x111086b5); f_11091040(cpu);
  { let v: u32 = cpu.r32(0x1dcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.or32(cpu.r32(0x4u32.wrapping_add(cpu.eax)), 0x400000u32); cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  pc = 0x111086c3; continue;
 }
 0x111086c3 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x111086ca); f_11107870(cpu);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1110e020(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1110e020); }
 let mut pc: u32 = 0x1110e020;
 loop { match pc {
 0x1110e020 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x1f2u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x12u32); }
  if !cpu.zf { pc = 0x1110e0be; continue; }
  pc = 0x1110e035; continue;
 }
 0x1110e035 => {
  { let v: u32 = cpu.r32(0x86u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1110e09e; continue; }
  pc = 0x1110e03f; continue;
 }
 0x1110e03f => {
  { let v: u32 = cpu.r32(0x1dcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x13u32; cpu.w32(0x1f2u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax.wrapping_add(0xa4u32); cpu.eax = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x49u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x1110e061); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x1110e06f); f_110f9de0(cpu);
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x1110e076); f_110f8970(cpu);
  { let v: u32 = cpu.r32(0x1dcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_add(0xa4u32); cpu.eax = v; }
  { let v = 0x27u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x1110e08e); cpu.call(t);
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1117518cu32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x226u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  pc = 0x1110e0a5; continue;
 }
 0x1110e09e => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x1110e0a5); f_110f3560(cpu);
  pc = 0x1110e0a5; continue;
 }
 0x1110e0a5 => {
  { let v: u32 = 0x0u32; cpu.w32(0x206u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x20eu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1110e0be => {
  { cpu.sub32(cpu.eax, 0x14u32); }
  if !cpu.zf { pc = 0x1110e142; continue; }
  pc = 0x1110e0c3; continue;
 }
 0x1110e0c3 => {
  { let v: u32 = cpu.r32(0x1dcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x206u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax.wrapping_add(0xa4u32); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x20eu32.wrapping_add(cpu.esi), v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x2bu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x1110e0ef); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x1110e0fd); f_110f9de0(cpu);
  { let v: u32 = cpu.r32(0x1dcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_add(0x8u32); cpu.eax = v; }
  { let v = 0x45800000u32; cpu.push(v); }
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x14u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x18u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1110e13d); f_110f59b0(cpu);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1110e142 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x1110e149); f_110f5270(cpu);
  { let v: u32 = 0x3dcccccdu32; cpu.w32(0x212u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1110f440(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1110f440); }
 let mut pc: u32 = 0x1110f440;
 loop { match pc {
 0x1110f440 => {
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x1110f44b); f_11111030(cpu);
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  if cpu.zf { pc = 0x1110f472; continue; }
  pc = 0x1110f451; continue;
 }
 0x1110f451 => {
  cpu.push(0x1110f456); f_110f8c90(cpu);
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x1110f466); f_110f89d0(cpu);
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x1110f46d); f_11110130(cpu);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1110f472 => {
  cpu.push(0x1110f477); f_1111ee70(cpu);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11111111(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11111111); }
 let mut pc: u32 = 0x11111111;
 loop { match pc {
 0x11111111 => {
  let t = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.push(0x11111114); cpu.call(t);
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x6u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1bcu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4c8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = 0x4c8u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  let t = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.push(0x11111133); cpu.call(t);
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1bcu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4c8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = 0x4c8u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  let t = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.push(0x11111151); cpu.call(t);
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = 0x32cu32.wrapping_add(cpu.esi); cpu.ebx = v; }
  { let v = 0x3u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1bcu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1dcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x11111174); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x111113d8; continue; }
  pc = 0x1111117c; continue;
 }
 0x1111117c => {
  { let v: u32 = cpu.r32(0x334u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x111113d8; continue; }
  pc = 0x1111118e; continue;
 }
 0x1111118e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1dcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ebp.wrapping_mul(1))); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if cpu.zf { pc = 0x11111289; continue; }
  pc = 0x111111a2; continue;
 }
 0x111111a2 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.edi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), 0x6u16); }
  if cpu.zf { pc = 0x111111b5; continue; }
  pc = 0x111111ab; continue;
 }
 0x111111ab => {
  { cpu.sub16((cpu.eax as u16), 0x2u16); }
  if !cpu.zf { pc = 0x11111289; continue; }
  pc = 0x111111b5; continue;
 }
 0x111111b5 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.and8((cpu.ecx as u8), 0x1u8); }
  if cpu.zf { pc = 0x11111289; continue; }
  pc = 0x111111c1; continue;
 }
 0x111111c1 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x111111f1; continue; }
  pc = 0x111111c5; continue;
 }
 0x111111c5 => {
  { cpu.sub16((cpu.eax as u16), 0x2u16); }
  if !cpu.zf { pc = 0x111111e3; continue; }
  pc = 0x111111cb; continue;
 }
 0x111111cb => {
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = 0x3a4u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  cpu.push(0x111111dc); f_11085a30(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u8 = ((!cpu.zf && cpu.sf == cpu.of)) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x111111e9; continue;
 }
 0x111111e3 => {
  { cpu.and8((cpu.ecx as u8), 0xcu8); }
  { let v: u8 = (!cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x111111e9; continue;
 }
 0x111111e9 => {
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if !cpu.zf { pc = 0x11111289; continue; }
  pc = 0x111111f1; continue;
 }
 0x111111f1 => {
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.edi)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf32(0x24u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.edi)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf32(0x28u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.edi)); cpu.fpush(v); }
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = 0x48u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x2cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11111214); f_11001d70(cpu);
  { let v: u32 = cpu.r32(0x1dcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x3cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x8u32); cpu.eax = v; }
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf32(0x30u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf32(0x34u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v: u32 = 0x30u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x38u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1111123f); f_11001d70(cpu);
  { let v: u32 = 0x3cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x54u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x50u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x11111252); f_11007e60(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x1111125c); f_11001d70(cpu);
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x14u32.wrapping_add(cpu.esp), v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x92u32.wrapping_add(cpu.esi)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if !cpu.zf { pc = 0x111112a8; continue; }
  pc = 0x11111289; continue;
 }
 0x11111289 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x334u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.ebp.wrapping_add(0x24u32); cpu.ebp = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if (cpu.sf != cpu.of) { pc = 0x1111118e; continue; }
  pc = 0x111112a3; continue;
 }
 0x111112a3 => {
  pc = 0x111113d8; continue;
 }
 0x111112a8 => {
  { let v: u32 = cpu.r32(0x3beu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x111112fe; continue; }
  pc = 0x111112b2; continue;
 }
 0x111112b2 => {
  { let v: u16 = (cpu.eax as u16); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { cpu.and16((cpu.ecx as u16), (cpu.ecx as u16)); }
  { let v: u32 = 0x78u32.wrapping_add(cpu.eax); cpu.edx = v; }
  if cpu.zf { pc = 0x111112fe; continue; }
  pc = 0x111112c2; continue;
 }
 0x111112c2 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(2))), 0x0u16); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x111112fe; continue; }
  pc = 0x111112df; continue;
 }
 0x111112df => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x111112ee; continue; }
  pc = 0x111112e5; continue;
 }
 0x111112e5 => {
  { let v: u16 = 0x0u16; cpu.w16(0xc8u32.wrapping_add(cpu.ebx), v); }
  pc = 0x111112ee; continue;
 }
 0x111112ee => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.edx); cpu.ecx = v; }
  cpu.push(0x111112fe); f_11003d70(cpu);
  pc = 0x111112fe; continue;
 }
 0x111112fe => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v: u16 = cpu.r16(0xc8u32.wrapping_add(cpu.edi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.and16((cpu.eax as u16), (cpu.eax as u16)); }
  { let v: u32 = 0x78u32.wrapping_add(cpu.ecx); cpu.ebx = v; }
  if cpu.zf { pc = 0x1111131b; continue; }
  pc = 0x11111313; continue;
 }
 0x11111313 => {
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  pc = 0x11111323; continue;
 }
 0x1111131b => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x11111323); f_11028f10(cpu);
  pc = 0x11111323; continue;
 }
 0x11111323 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.edx = v; }
  { let v: u32 = 0x3c2u32.wrapping_add(cpu.esi); cpu.ebp = v; }
  { let v: u16 = cpu.inc16(cpu.r16(0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(2)))); cpu.w16(0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(2)), v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(2)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x3beu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x3dau32.wrapping_add(cpu.esi), v); }
  cpu.push(0x11111364); f_110f8c90(cpu);
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x1111136b); f_11001e10(cpu);
  { let v = cpu.rf32(0x11175160u32) / cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x58u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11111381); f_11001dd0(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x34u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x1111138b); f_11001d70(cpu);
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x3ceu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x3d2u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x3d6u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x60u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x111113be); f_11001d50(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x4cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x111113c8); f_11001d70(cpu);
  { let v: u32 = 0x48u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xb2u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  cpu.push(0x111113d8); f_11001d70(cpu);
  pc = 0x111113d8; continue;
 }
 0x111113d8 => {
  { let v: u32 = cpu.r32(0x3beu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u8 = (!cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.add32(cpu.esp, 0x50u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11112fd8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11112fd8); }
 let mut pc: u32 = 0x11112fd8;
 loop { match pc {
 0x11112fd8 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { cpu.push(0x2b); }
  { let v: u8 = (cpu.eax as u8).wrapping_add(cpu.r8(0x0u32.wrapping_add(cpu.esi))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.esi))); cpu.eax = v; }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x6u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { let v: u32 = cpu.add32(cpu.eax, 0x90909090u32); cpu.eax = v; }
  {  }
  {  }
  {  }
  {  }
  f_11113000(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11114444(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11114444); }
 let mut pc: u32 = 0x11114444;
 loop { match pc {
 0x11114444 => {
  cpu.push(0x11114449); f_11003d70(cpu);
  { let v: u32 = cpu.ebp; cpu.w32(0x1e0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x1dcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x8u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x70u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x1111446d); f_11001d50(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x11114477); f_11001d70(cpu);
  { let v: u32 = 0xb2u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v: u32 = 0x80u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x194u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1111449c); f_1100cf50(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x8cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x111144a9); f_11001d70(cpu);
  { let v: u32 = 0x64u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = 0x88u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x111144ba); f_1102a110(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x111144c1); f_11007ee0(cpu);
  { let v = cpu.st(0); cpu.wf32(0xcu32.wrapping_add(cpu.esp), v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x111763c8u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if !cpu.zf { pc = 0x111146f0; continue; }
  pc = 0x111144d6; continue;
 }
 0x111144d6 => {
  { let v = cpu.rf32(0x31cu32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { cpu.sub32(cpu.edi, cpu.ebp); }
  if !cpu.zf { pc = 0x11114693; continue; }
  pc = 0x111144e4; continue;
 }
 0x111144e4 => {
  { let a = cpu.st(0); let b = cpu.rf32(0x11176440u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if cpu.zf { pc = 0x111146f0; continue; }
  pc = 0x111144f5; continue;
 }
 0x111144f5 => {
  pc = 0x111146a0; continue;
 }
 0x11114693 => {
  { let a = cpu.st(0); let b = cpu.rf32(0x11175160u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if cpu.zf { pc = 0x111146f0; continue; }
  pc = 0x111146a0; continue;
 }
 0x111146a0 => {
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x11175194u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x111146d1; continue; }
  pc = 0x111146b2; continue;
 }
 0x111146b2 => {
  { let v: u32 = cpu.r32(0x9au32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x111146c0); f_111173d0(cpu);
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x111146c7); f_1111f580(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xa0u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x111146d1 => {
  { let v: u32 = cpu.r32(0x300u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x111146df); f_111173d0(cpu);
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x111146e6); f_1111f580(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xa0u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x111146f0 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x72u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x111146fa); f_11113b40(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xa0u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11119140(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11119140); }
 let mut pc: u32 = 0x11119140;
 loop { match pc {
 0x11119140 => {
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v = 0xcu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x1111914e); cpu.call(t);
  { let v: u32 = 0xffffffffu32; cpu.w32(0x86u32.wrapping_add(cpu.esi), v); }
  pc = 0x11119948; continue;
 }
 0x11119948 => {
  { let v: u32 = cpu.r32(0x74u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x70u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111236fc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111236fc); }
 let mut pc: u32 = 0x111236fc;
 loop { match pc {
 0x111236fc => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x0u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.add32(cpu.edx, cpu.r32(0x90909090u32.wrapping_add(cpu.eax))); cpu.edx = v; }
  f_11123710(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1112d070(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1112d070); }
 let mut pc: u32 = 0x1112d070;
 loop { match pc {
 0x1112d070 => {
  { let v: u32 = 0x3u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11137580(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11137580); }
 let mut pc: u32 = 0x11137580;
 loop { match pc {
 0x11137580 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x2cu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x1113758e); f_11137510(cpu);
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x11137595); f_11132ad0(cpu);
  { cpu.sub32(cpu.r32(0x30u32.wrapping_add(cpu.esi)), 0x2u32); }
  if !cpu.zf { pc = 0x111375b9; continue; }
  pc = 0x1113759b; continue;
 }
 0x1113759b => {
  { let v: u32 = cpu.r16(0x1eu32.wrapping_add(cpu.esi)) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r16(0x1cu32.wrapping_add(cpu.esi)) as i16 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = cpu.r16(0x1au32.wrapping_add(cpu.esi)) as i16 as i32 as u32; cpu.edx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r16(0x18u32.wrapping_add(cpu.esi)) as i16 as i32 as u32; cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x111375b6); f_1112f9d0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  pc = 0x111375b9; continue;
 }
 0x111375b9 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x4cu32.wrapping_add(cpu.edx)); cpu.push(0x111375c0); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11137826; continue; }
  pc = 0x111375c8; continue;
 }
 0x111375c8 => {
  { let v: u32 = 0xccu32.wrapping_add(cpu.esi); cpu.ebx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x111375dc); f_111326d0(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.r16(0x18u32.wrapping_add(cpu.esi)) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x5u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r16(0x1cu32.wrapping_add(cpu.esi)) as i16 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { cpu.sub32(cpu.edi, 0xffffffffu32); }
  { let v: u32 = cpu.ecx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11137826; continue; }
  pc = 0x11137600; continue;
 }
 0x11137600 => {
  { let v: u32 = cpu.r16(0x1eu32.wrapping_add(cpu.esi)) as i16 as i32 as u32; cpu.edx = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ebx)), cpu.edx); }
  if (cpu.sf == cpu.of) { pc = 0x11137826; continue; }
  pc = 0x1113760c; continue;
 }
 0x1113760c => {
  pc = 0x11137612; continue;
 }
 0x1113760e => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  pc = 0x11137612; continue;
 }
 0x11137612 => {
  { cpu.sub32(cpu.edi, cpu.r32(0x84u32.wrapping_add(cpu.esi))); }
  if (cpu.sf == cpu.of) { pc = 0x11137625; continue; }
  pc = 0x1113761a; continue;
 }
 0x1113761a => {
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edi.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  pc = 0x11137627; continue;
 }
 0x11137625 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x11137627; continue;
 }
 0x11137627 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x118u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  cpu.push(0x11137633); f_11026e10(cpu);
  { let v: u32 = cpu.r16(0x1au32.wrapping_add(cpu.esi)) as i16 as i32 as u32; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x84u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r16(0x18u32.wrapping_add(cpu.esi)) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.ebp.wrapping_add(cpu.ecx); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x5u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { cpu.sub32(cpu.edi, cpu.edx); }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  if (cpu.sf == cpu.of) { pc = 0x11137664; continue; }
  pc = 0x11137659; continue;
 }
 0x11137659 => {
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.edi.wrapping_mul(4))); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  pc = 0x11137666; continue;
 }
 0x11137664 => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x11137666; continue;
 }
 0x11137666 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.r32(0x54u32.wrapping_add(cpu.esi))); }
  if !cpu.zf { pc = 0x1113767b; continue; }
  pc = 0x1113766f; continue;
 }
 0x1113766f => {
  { let v: u32 = 0x98u32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  pc = 0x11137692; continue;
 }
 0x1113767b => {
  { let v: u32 = cpu.r32(0x1au32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11137686); f_111374c0(cpu);
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  pc = 0x11137692; continue;
 }
 0x11137692 => {
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.edi)), 0x0u16); }
  if cpu.zf { pc = 0x111377cc; continue; }
  pc = 0x1113769c; continue;
 }
 0x1113769c => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.shl32(cpu.edx, 1u32); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 1u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = 0x120u32.wrapping_add(cpu.esi); cpu.ebx = v; }
  { let v: u32 = 0x118u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.ebp.wrapping_add(cpu.ecx); cpu.ebp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x111376da); f_11026e80(cpu);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  pc = 0x111376e0; continue;
 }
 0x111376e0 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x111376f1; continue; }
  pc = 0x111376e4; continue;
 }
 0x111376e4 => {
  { cpu.sub32(cpu.eax, cpu.r32(0x4u32.wrapping_add(cpu.ebx))); }
  if (cpu.sf == cpu.of) { pc = 0x111376f1; continue; }
  pc = 0x111376e9; continue;
 }
 0x111376e9 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.edx); cpu.ecx = v; }
  pc = 0x111376f3; continue;
 }
 0x111376f1 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x111376f3; continue;
 }
 0x111376f3 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), 0x1cu8); }
  if cpu.zf { pc = 0x111376fb; continue; }
  pc = 0x111376f8; continue;
 }
 0x111376f8 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x111376e0; continue;
 }
 0x111376fb => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.edx = v; }
  { let v: u32 = 0x118u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11137711); f_11026e10(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x11137724; continue; }
  pc = 0x11137719; continue;
 }
 0x11137719 => {
  { cpu.sub32(cpu.ecx, cpu.r32(0x4u32.wrapping_add(cpu.ebx))); }
  if (cpu.sf == cpu.of) { pc = 0x11137724; continue; }
  pc = 0x1113771e; continue;
 }
 0x1113771e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  pc = 0x11137726; continue;
 }
 0x11137724 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  pc = 0x11137726; continue;
 }
 0x11137726 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x68u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11137746); f_111364e0(cpu);
  { let v = cpu.rf32(0x12u32.wrapping_add(cpu.edi)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x11175164u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.ebx.wrapping_add(cpu.eax); cpu.ebx = v; }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if !cpu.zf { pc = 0x11137764; continue; }
  pc = 0x1113775f; continue;
 }
 0x1113775f => {
  { let v = (cpu.r32(0xeu32.wrapping_add(cpu.edi)) as i32 as f64); cpu.fpush(v); }
  pc = 0x11137767; continue;
 }
 0x11137764 => {
  { let v = (cpu.r32(0xau32.wrapping_add(cpu.edi)) as i32 as f64); cpu.fpush(v); }
  pc = 0x11137767; continue;
 }
 0x11137767 => {
  { let v = cpu.st(0) * cpu.rf32(0x16u32.wrapping_add(cpu.edi)); cpu.set_st(0, v); }
  cpu.push(0x1113776f); f_11162158(cpu);
  { let v: u32 = cpu.r32(0x111855d4u32); cpu.ecx = v; }
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.edi)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x38u32.wrapping_add(cpu.eax)); cpu.push(0x11137784); cpu.call(t);
  { let v: u32 = cpu.r32(0x12u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x16u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xeu32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x10u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xau32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x6u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x2u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  let t = cpu.r32(0x18u32.wrapping_add(cpu.edx)); cpu.push(0x111377ad); cpu.call(t);
  { let v: u32 = cpu.r32(0x111855d4u32); cpu.ecx = v; }
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.edi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  let t = cpu.r32(0x3cu32.wrapping_add(cpu.edx)); cpu.push(0x111377bc); cpu.call(t);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0x6u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ebx.wrapping_mul(1)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  pc = 0x111377da; continue;
 }
 0x111377cc => {
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x111377da; continue;
 }
 0x111377da => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x68u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x118u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x111377f7); f_111364e0(cpu);
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  let t = cpu.r32(0x4cu32.wrapping_add(cpu.eax)); cpu.push(0x1113780a); cpu.call(t);
  { cpu.sub32(cpu.edi, cpu.eax); }
  if cpu.zf { pc = 0x11137826; continue; }
  pc = 0x1113780e; continue;
 }
 0x1113780e => {
  { let v: u32 = cpu.r16(0x1eu32.wrapping_add(cpu.esi)) as i16 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xccu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0xccu32.wrapping_add(cpu.esi); cpu.ebx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x1113760e; continue; }
  pc = 0x11137826; continue;
 }
 0x11137826 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = 0x9u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  let t = cpu.r32(0x10u32.wrapping_add(cpu.edx)); cpu.push(0x11137831); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11139550(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11139550); }
 let mut pc: u32 = 0x11139550;
 loop { match pc {
 0x111394de => {
  { let v: u32 = cpu.adc32(cpu.edx, cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.adc32(cpu.r32(0x13u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4))), cpu.ecx); cpu.w32(0x13u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.adc32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax.wrapping_add(0x5050505u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x5050505u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x5050105u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x5050505u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x5050505u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x5050505u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x5020505u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x1050505u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x5050505u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x3050505u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x5050505u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x5050505u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x5050500u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x5050505u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x5050505u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x5050505u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x5050505u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x5050505u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x5050505u32); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0x4050505u32); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx); cpu.ecx = v; }
  pc = 0x11139550; continue;
 }
 0x11139550 => {
  if (!cpu.cf && !cpu.zf) { pc = 0x111394de; continue; }
  pc = 0x11139552; continue;
 }
 0x11139552 => {
  { let v: u32 = cpu.adc32(cpu.edx, cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.edx = v; }
  { let v = cpu.flags(); cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx); cpu.edx = v; }
  { let v: u32 = cpu.adc32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), cpu.ebp); cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let _ = cpu.r16(0x0u32.wrapping_add(cpu.ebx)); }
  { let v: u32 = cpu.adc32(cpu.ebx, cpu.eax); cpu.ebx = v; }
  { let _ = cpu.r16(0x0u32.wrapping_add(cpu.ebx)); }
  { let v: u32 = cpu.adc32(cpu.r32(0xffffff8fu32.wrapping_add(cpu.ebp)), cpu.esp); cpu.w32(0xffffff8fu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.adc32(cpu.edx, cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.edx = v; }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  f_11139570(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113b610(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113b610); }
 let mut pc: u32 = 0x1113b610;
 loop { match pc {
 0x1113b610 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x24u32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.sub32(cpu.eax, 0x9u32); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  if (!cpu.cf && !cpu.zf) { pc = 0x1113bbfb; continue; }
  pc = 0x1113b627; continue;
 }
 0x1113b627 => {
  { let v: u32 = cpu.xor32(cpu.ecx, cpu.ecx); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x1113bc1cu32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  pc = cpu.r32(0x1113bc08u32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x1113b636 => {
  { let v: u32 = 0x0u32; cpu.w32(0x78u32.wrapping_add(cpu.ebx), v); }
  let t = cpu.r32(0x111856ecu32); cpu.push(0x1113b643); cpu.call(t);
  { let v: u32 = 0xc3fa0000u32; cpu.w32(0x70u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x664u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x660u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.edx, 1u32); cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_sub(0xf0u32); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(0x140u32); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1113b66e); f_1112d750(cpu);
  { let v: u32 = 0x280u32; cpu.w32(0x20u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = 0x1e0u32; cpu.w32(0x24u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x111855d4u32); cpu.ecx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x401u32; cpu.push(v); }
  { let v = 0x2264u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  let t = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.push(0x1113b693); cpu.call(t);
  { let v: u32 = cpu.r32(0x111855d4u32); cpu.ecx = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.esi = v; }
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  let t = cpu.r32(0x14u32.wrapping_add(cpu.edx)); cpu.push(0x1113b6aa); cpu.call(t);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x401u32; cpu.push(v); }
  { let v = 0x2265u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x6u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x68u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x111855d4u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  let t = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.push(0x1113b6cb); cpu.call(t);
  { let v: u32 = cpu.r32(0x111855d4u32); cpu.ecx = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.esi = v; }
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  let t = cpu.r32(0x14u32.wrapping_add(cpu.edx)); cpu.push(0x1113b6e2); cpu.call(t);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x6u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x6cu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x6u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1113b6fc); f_11161add(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x7cu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x6u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 2u32); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1113b70f); f_11161add(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x80u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x6u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xau32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x80u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x6u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xau32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x80u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x6u32.wrapping_add(cpu.ecx)); cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = cpu.edx; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1113b7ba; continue; }
  pc = 0x1113b76f; continue;
 }
 0x1113b76f => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { cpu.sub8((cpu.ecx as u8), 0xau8); }
  if cpu.zf { pc = 0x1113b79f; continue; }
  pc = 0x1113b778; continue;
 }
 0x1113b778 => {
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.eax); cpu.edx = v; }
  pc = 0x1113b77c; continue;
 }
 0x1113b77c => {
  { cpu.sub8((cpu.ecx as u8), 0xdu8); }
  if cpu.zf { pc = 0x1113b797; continue; }
  pc = 0x1113b781; continue;
 }
 0x1113b781 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.esi)), 0x0u8); }
  if cpu.zf { pc = 0x1113b797; continue; }
  pc = 0x1113b786; continue;
 }
 0x1113b786 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.edi); }
  if (cpu.sf == cpu.of) { pc = 0x1113b797; continue; }
  pc = 0x1113b78d; continue;
 }
 0x1113b78d => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub8((cpu.ecx as u8), 0xau8); }
  if !cpu.zf { pc = 0x1113b77c; continue; }
  pc = 0x1113b797; continue;
 }
 0x1113b797 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  pc = 0x1113b79f; continue;
 }
 0x1113b79f => {
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebp.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.edx).wrapping_add(cpu.ebp.wrapping_mul(1)); cpu.edx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebp.wrapping_mul(1)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x6u32.wrapping_add(cpu.ecx)); cpu.edi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.edx, cpu.edi); }
  if (cpu.sf != cpu.of) { pc = 0x1113b76f; continue; }
  pc = 0x1113b7ba; continue;
 }
 0x1113b7ba => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x6u32.wrapping_add(cpu.edx)); cpu.ebp = v; }
  { cpu.and32(cpu.ebp, cpu.ebp); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1113b822; continue; }
  pc = 0x1113b7cd; continue;
 }
 0x1113b7cd => {
  pc = 0x1113b7d3; continue;
 }
 0x1113b7cf => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  pc = 0x1113b7d3; continue;
 }
 0x1113b7d3 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { cpu.sub8((cpu.ecx as u8), 0xau8); }
  if cpu.zf { pc = 0x1113b7ff; continue; }
  pc = 0x1113b7dc; continue;
 }
 0x1113b7dc => {
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.esi); cpu.edi = v; }
  pc = 0x1113b7e4; continue;
 }
 0x1113b7e4 => {
  { cpu.sub8((cpu.ecx as u8), 0xdu8); }
  if cpu.zf { pc = 0x1113b7ff; continue; }
  pc = 0x1113b7e9; continue;
 }
 0x1113b7e9 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); }
  if cpu.zf { pc = 0x1113b7ff; continue; }
  pc = 0x1113b7ee; continue;
 }
 0x1113b7ee => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebp); }
  if (cpu.sf == cpu.of) { pc = 0x1113b7ff; continue; }
  pc = 0x1113b7f5; continue;
 }
 0x1113b7f5 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8((cpu.ecx as u8), 0xau8); }
  if !cpu.zf { pc = 0x1113b7e4; continue; }
  pc = 0x1113b7ff; continue;
 }
 0x1113b7ff => {
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  { let v: u32 = 0x1u32.wrapping_add(cpu.edx).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(1)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x6u32.wrapping_add(cpu.edx)); cpu.ebp = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (cpu.sf != cpu.of) { pc = 0x1113b7cf; continue; }
  pc = 0x1113b822; continue;
 }
 0x1113b822 => {
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x1113b829); f_11136420(cpu);
  { let v: u32 = cpu.eax.wrapping_sub(0x5u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = (cpu.r32(0x3cu32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x74u32.wrapping_add(cpu.ebx), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x111855d4u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  let t = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.push(0x1113b84a); cpu.call(t);
  { let v: u32 = cpu.r32(0x111855d4u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  let t = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.push(0x1113b85a); cpu.call(t);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x11185e60u32, v); }
  cpu.push(0x1113b869); f_1112c910(cpu);
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x1113b870); f_1112e130(cpu);
  { let v: u32 = cpu.eax.wrapping_add(0x8u32); cpu.eax = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x20u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x1113b880); cpu.call(t);
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = 0x40400000u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1d8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = 0xffu32.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  let t = cpu.r32(0x54u32.wrapping_add(cpu.edx)); cpu.push(0x1113b8a2); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x24u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 0x1113b8ae => {
  let t = cpu.r32(0x111856ecu32); cpu.push(0x1113b8b4); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  let t = cpu.r32(0x5cu32.wrapping_add(cpu.eax)); cpu.push(0x1113b8c3); cpu.call(t);
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x80u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x1113b8ef; continue; }
  pc = 0x1113b8db; continue;
 }
 0x1113b8db => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1117657cu32); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x70u32.wrapping_add(cpu.ebx)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x70u32.wrapping_add(cpu.ebx), v); cpu.fpop(); }
  pc = 0x1113b8ef; continue;
 }
 0x1113b8ef => {
  { let v = cpu.rf32(0x70u32.wrapping_add(cpu.ebx)); cpu.fpush(v); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  cpu.push(0x1113b8f9); f_11162158(cpu);
  { let v: u32 = cpu.r32(0x111855d4u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0xa0u32); cpu.eax = v; }
  { let v = 0x2267u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  let t = cpu.r32(0x38u32.wrapping_add(cpu.edx)); cpu.push(0x1113b919); cpu.call(t);
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.eax)); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = 0xbf800000u32; cpu.push(v); }
  { let v = 0x3f800000u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebx)); cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.ebp.wrapping_add(cpu.esi); cpu.ebp = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x660u32.wrapping_add(cpu.edi)); cpu.ebp = v; }
  { let v: u32 = cpu.shr32(cpu.ebp, 1u32); cpu.ebp = v; }
  { let v: u32 = cpu.ebp.wrapping_sub(cpu.ecx); cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  let t = cpu.r32(0x14u32.wrapping_add(cpu.edx)); cpu.push(0x1113b94d); cpu.call(t);
  { let v: u32 = cpu.r32(0x111855d4u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x660u32.wrapping_add(cpu.edi)); cpu.ebp = v; }
  { let v = 0x2267u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.shr32(cpu.ebp, 1u32); cpu.ebp = v; }
  let t = cpu.r32(0x3cu32.wrapping_add(cpu.eax)); cpu.push(0x1113b965); cpu.call(t);
  { let v: u32 = cpu.r32(0x111855d4u32); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x2268u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  let t = cpu.r32(0x38u32.wrapping_add(cpu.edx)); cpu.push(0x1113b977); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v = 0xbf800000u32; cpu.push(v); }
  { let v = 0x3f800000u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  let t = cpu.r32(0x14u32.wrapping_add(cpu.eax)); cpu.push(0x1113b9a3); cpu.call(t);
  { let v: u32 = cpu.r32(0x111855d4u32); cpu.ecx = v; }
  { let v = 0x2268u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  let t = cpu.r32(0x3cu32.wrapping_add(cpu.edx)); cpu.push(0x1113b9b3); cpu.call(t);
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.edi)); cpu.edi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi.wrapping_add(cpu.edi); cpu.esi = v; }
  { let v = (cpu.r32(0x1cu32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x70u32.wrapping_add(cpu.ebx)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0) / cpu.rf32(0x74u32.wrapping_add(cpu.ebx)); cpu.set_st(0, v); }
  cpu.push(0x1113b9df); f_11162158(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x68u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1113ba88; continue; }
  pc = 0x1113b9ee; continue;
 }
 0x1113b9ee => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), 0x0u8); }
  if cpu.zf { pc = 0x1113ba1c; continue; }
  pc = 0x1113b9f7; continue;
 }
 0x1113b9f7 => {
  { let v: u32 = cpu.ebp; cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.ecx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  pc = 0x1113ba09; continue;
 }
 0x1113ba05 => {
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  pc = 0x1113ba09; continue;
 }
 0x1113ba09 => {
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1113ba18; continue; }
  pc = 0x1113ba0f; continue;
 }
 0x1113ba0f => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.ecx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if !cpu.zf { pc = 0x1113ba05; continue; }
  pc = 0x1113ba18; continue;
 }
 0x1113ba18 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  pc = 0x1113ba1c; continue;
 }
 0x1113ba1c => {
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  { let v: u32 = cpu.eax; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1113ba4d; continue; }
  pc = 0x1113ba2d; continue;
 }
 0x1113ba2d => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xfffffffbu32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1113ba4a); f_111364e0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x20u32); cpu.esp = v; }
  pc = 0x1113ba4d; continue;
 }
 0x1113ba4d => {
  { let v = (cpu.r32(0x14u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x74u32.wrapping_add(cpu.ebx)); cpu.set_st(0, v); }
  cpu.push(0x1113ba59); f_11162158(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.edi).wrapping_add(cpu.ebp.wrapping_mul(1)); cpu.ebp = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x1u32.wrapping_add(cpu.eax).wrapping_add(cpu.edi.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.esi, 0x1e0u32); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1113bbfb; continue; }
  pc = 0x1113ba7d; continue;
 }
 0x1113ba7d => {
  { let v: u32 = cpu.r32(0x68u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.sub32(cpu.ebp, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1113b9ee; continue; }
  pc = 0x1113ba88; continue;
 }
 0x1113ba88 => {
  { let v = (cpu.r32(0x3cu32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x74u32.wrapping_add(cpu.ebx)); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  cpu.push(0x1113ba98); f_11162158(cpu);
  { let v: u32 = cpu.r32(0x111855d4u32); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x2266u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x20u32); cpu.esi = v; }
  let t = cpu.r32(0x38u32.wrapping_add(cpu.edx)); cpu.push(0x1113bab1); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v = 0xbf800000u32; cpu.push(v); }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v = 0x3f800000u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x58u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x660u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 1u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.eax); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  let t = cpu.r32(0x14u32.wrapping_add(cpu.edx)); cpu.push(0x1113baea); cpu.call(t);
  { let v: u32 = cpu.r32(0x111855d4u32); cpu.ecx = v; }
  { let v = 0x2266u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  let t = cpu.r32(0x3cu32.wrapping_add(cpu.edx)); cpu.push(0x1113bafa); cpu.call(t);
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.edi)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.edi); cpu.esi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x30u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x70u32.wrapping_add(cpu.ebx)) - cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0) / cpu.rf32(0x74u32.wrapping_add(cpu.ebx)); cpu.set_st(0, v); }
  cpu.push(0x1113bb24); f_11162158(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x6cu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1113bbc0; continue; }
  pc = 0x1113bb33; continue;
 }
 0x1113bb33 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edi)), 0x0u8); }
  if cpu.zf { pc = 0x1113bb56; continue; }
  pc = 0x1113bb3c; continue;
 }
 0x1113bb3c => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.edi); cpu.edx = v; }
  pc = 0x1113bb44; continue;
 }
 0x1113bb44 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(1)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1113bb52; continue; }
  pc = 0x1113bb4b; continue;
 }
 0x1113bb4b => {
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), 0x0u8); }
  if !cpu.zf { pc = 0x1113bb44; continue; }
  pc = 0x1113bb52; continue;
 }
 0x1113bb52 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  pc = 0x1113bb56; continue;
 }
 0x1113bb56 => {
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  { let v: u32 = cpu.eax; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1113bb85; continue; }
  pc = 0x1113bb67; continue;
 }
 0x1113bb67 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1113bb82); f_111364e0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x20u32); cpu.esp = v; }
  pc = 0x1113bb85; continue;
 }
 0x1113bb85 => {
  { let v = (cpu.r32(0x14u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x74u32.wrapping_add(cpu.ebx)); cpu.set_st(0, v); }
  cpu.push(0x1113bb91); f_11162158(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.edi).wrapping_add(cpu.ebp.wrapping_mul(1)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ebp.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { cpu.sub32(cpu.esi, 0x1e0u32); }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1113bbfb; continue; }
  pc = 0x1113bbb5; continue;
 }
 0x1113bbb5 => {
  { let v: u32 = cpu.r32(0x6cu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1113bb33; continue; }
  pc = 0x1113bbc0; continue;
 }
 0x1113bbc0 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.sf == cpu.of) { pc = 0x1113bbfb; continue; }
  pc = 0x1113bbc4; continue;
 }
 0x1113bbc4 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = 0xc3fa0000u32; cpu.w32(0x70u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x24u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 0x1113bbd7 => {
  { let v: u32 = cpu.r32(0x58u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  let t = cpu.r32(0x18u32.wrapping_add(cpu.edx)); cpu.push(0x1113bbe2); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x24u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 0x1113bbee => {
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u8 = (cpu.zf) as u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx; cpu.w32(0x78u32.wrapping_add(cpu.ebx), v); }
  pc = 0x1113bbfb; continue;
 }
 0x1113bbfb => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x24u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113bc30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113bc30); }
 let mut pc: u32 = 0x1113bc30;
 loop { match pc {
 0x1113bc30 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1113bc3c); f_11162dd8(cpu);
  { let v: u32 = cpu.r32(0x80u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1113bc48); f_11162dd8(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x1113bc52); f_1112d200(cpu);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113f1d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113f1d0); }
 let mut pc: u32 = 0x1113f1d0;
 loop { match pc {
 0x1113f1d0 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.ecx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)) | (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ebx)) | (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x5u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { cpu.push(0x2b); }
  { let v: u8 = cpu.or8(cpu.r8(0x0u32.wrapping_add(cpu.edi)), (cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  {  }
  f_1113f1e0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11140c38(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11140c38); }
 let mut pc: u32 = 0x11140c38;
 loop { match pc {
 0x11140c38 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { let v: u8 = (cpu.eax as u8).wrapping_add(cpu.r8(0x0u32.wrapping_add(cpu.esi))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.push(0x2b); }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.esi))); cpu.eax = v; }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { let v: u8 = cpu.add8((cpu.eax as u8), 0x5u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.unimplemented(0x11140c48, "Retf");
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11140c48(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11140c48); }
 let mut pc: u32 = 0x11140c48;
 loop { match pc {
 0x11140c48 => {
  cpu.unimplemented(0x11140c48, "Retf");
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11141808(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11141808); }
 let mut pc: u32 = 0x11141808;
 loop { match pc {
 0x11141808 => {
  { let v = 0x89111415u32; cpu.push(v); }
  { let v: u32 = cpu.adc32(cpu.eax, 0x16071114u32); cpu.eax = v; }
  { let v: u8 = cpu.adc8((cpu.eax as u8), 0x11u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = cpu.adc8((cpu.eax as u8), 0x11u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.adc32(cpu.eax, 0x164b1114u32); cpu.eax = v; }
  { let v: u8 = cpu.adc8((cpu.eax as u8), 0x11u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.scas(1, 0); }
  { cpu.push(0x2b); }
  { let v: u8 = cpu.adc8((cpu.eax as u8), 0x11u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.and8((cpu.edx as u8), cpu.r8(0x0u32.wrapping_add(cpu.edi))); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.adc8((cpu.eax as u8), 0x11u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.rcl32(cpu.r32(0x0u32.wrapping_add(cpu.edi)), (cpu.ecx & 0xff)); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.adc8((cpu.eax as u8), 0x11u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = (cpu.eax as u8).wrapping_add(cpu.r8(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x5u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) | (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { cpu.pop(); }
  { cpu.pop(); }
  { cpu.pop(); }
  { cpu.pop(); }
  { cpu.pop(); }
  {  }
  {  }
  {  }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x11141898); f_1112d200(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.add32(cpu.eax, 0xcu32); cpu.eax = v; }
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1eu32; cpu.push(v); }
  { let v: u32 = 0x111855d8u32; cpu.ecx = v; }
  cpu.push(0x111418af); f_1112f150(cpu);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1114182c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1114182c); }
 let mut pc: u32 = 0x1114182c;
 loop { match pc {
 0x1114182c => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = (cpu.eax as u8).wrapping_add(cpu.r8(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x5u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) | (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { cpu.pop(); }
  { cpu.pop(); }
  { cpu.pop(); }
  { cpu.pop(); }
  { cpu.pop(); }
  {  }
  {  }
  {  }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x11141898); f_1112d200(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.add32(cpu.eax, 0xcu32); cpu.eax = v; }
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1eu32; cpu.push(v); }
  { let v: u32 = 0x111855d8u32; cpu.ecx = v; }
  cpu.push(0x111418af); f_1112f150(cpu);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11141890(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11141890); }
 let mut pc: u32 = 0x11141890;
 loop { match pc {
 0x11141890 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x11141898); f_1112d200(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.add32(cpu.eax, 0xcu32); cpu.eax = v; }
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1eu32; cpu.push(v); }
  { let v: u32 = 0x111855d8u32; cpu.ecx = v; }
  cpu.push(0x111418af); f_1112f150(cpu);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11142330(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11142330); }
 let mut pc: u32 = 0x11142330;
 loop { match pc {
 0x11142330 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.ecx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)).wrapping_add(cpu.ecx); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)) | (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(1)))); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.or8(cpu.r8(0x90900706u32), (cpu.eax as u8)); cpu.w8(0x90900706u32, v); }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  f_11142350(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11142700(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11142700); }
 let mut pc: u32 = 0x11142700;
 loop { match pc {
 0x11142700 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x12cu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = 0x530u32; cpu.push(v); }
  cpu.push(0x11142716); f_1112de40(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u8 = cpu.r8(0x1118611cu32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), 0x1u8); }
  if !cpu.zf { pc = 0x11142757; continue; }
  pc = 0x11142721; continue;
 }
 0x11142721 => {
  { let v: u8 = (cpu.eax as u8); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = 0xc0180018u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1118610cu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x11186110u32, v); }
  { let v: u8 = (cpu.edx as u8) | 0x1u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = 0xc0300000u32; cpu.eax = v; }
  { let v = 0x11142c80u32; cpu.push(v); }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x1118611cu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x11186114u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x11186118u32, v); }
  cpu.push(0x11142754); f_111618ba(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x11142757; continue;
 }
 0x11142757 => {
  { let v: u8 = cpu.r8(0x1118611cu32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), 0x2u8); }
  if !cpu.zf { pc = 0x11142791; continue; }
  pc = 0x11142760; continue;
 }
 0x11142760 => {
  { let v: u8 = (cpu.eax as u8); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = 0xffff0000u32; cpu.eax = v; }
  { let v: u8 = (cpu.edx as u8) | 0x2u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v = 0x11142c70u32; cpu.push(v); }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x1118611cu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x111860fcu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x11186100u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x11186104u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x11186108u32, v); }
  cpu.push(0x1114278e); f_111618ba(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x11142791; continue;
 }
 0x11142791 => {
  { let v: u32 = cpu.r32(0x144u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, 0x9u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x11142c22; continue; }
  pc = 0x111427a8; continue;
 }
 0x111427a8 => {
  pc = cpu.r32(0x11142c3cu32.wrapping_add(cpu.eax.wrapping_mul(4))); continue;
 }
 0x111427af => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v = 0x11184f74u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  let t = cpu.r32(0x2cu32.wrapping_add(cpu.edx)); cpu.push(0x111427bb); cpu.call(t);
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x111427c3); f_1112d7c0(cpu);
  { let v = 0x52au32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x111427cf); f_1112de40(cpu);
  { let v = 0x52bu32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x30u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x111427e2); f_1112de40(cpu);
  { let v = 0x52bu32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x50u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x111427f1); f_1112de40(cpu);
  { let v: u32 = cpu.r32(0x111860fcu32); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x40u32); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x11186100u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x11186104u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x11186108u32); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  cpu.push(0x11142822); f_1112de40(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x11142829); f_11131770(cpu);
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x11142832); f_1112de40(cpu);
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = 0xc1200000u32; cpu.w32(0xa4u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x11142847); f_1112de40(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x1114284e); f_11131770(cpu);
  { let v = 0x7u32; cpu.push(v); }
  { let v = 0x111820d0u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x1114285c); f_1112dff0(cpu);
  { let v: u32 = cpu.r32(0x140u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u8 = (cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax; cpu.w32(0x68u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x111855d4u32); cpu.ecx = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = 0x40u32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v = 0x100u32; cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_add(0x2219u32); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x44u32.wrapping_add(cpu.edx)); cpu.push(0x1114288d); cpu.call(t);
  { let v: u32 = 0x3cu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = 0x7cu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11142899); f_11161b00(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if !cpu.zf { pc = 0x111428c1; continue; }
  pc = 0x111428a2; continue;
 }
 0x111428a2 => {
  { let v = 0x531u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x111428ae); f_1112de40(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = 0x11184f74u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  let t = cpu.r32(0x2cu32.wrapping_add(cpu.edx)); cpu.push(0x111428ba); cpu.call(t);
  { let v: u32 = 0x3cu32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  pc = 0x111428db; continue;
 }
 0x111428c1 => {
  { let v = 0x531u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x111428cf); f_1112de40(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = 0x3cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  let t = cpu.r32(0x2cu32.wrapping_add(cpu.edx)); cpu.push(0x111428db); cpu.call(t);
  pc = 0x111428db; continue;
 }
 0x111428db => {
  { let v = 0x52fu32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x111428e7); f_1112de40(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  let t = cpu.r32(0x2cu32.wrapping_add(cpu.edx)); cpu.push(0x111428f0); cpu.call(t);
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x111855d0u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x660u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x111855d0u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x664u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x12cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 0x11142924 => {
  { let v: u32 = cpu.r32(0x140u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.sub16(cpu.r16(0x16u32.wrapping_add(cpu.ecx)), 0x1u16); }
  if !cpu.zf { pc = 0x11142a7e; continue; }
  pc = 0x11142936; continue;
 }
 0x11142936 => {
  { let v: u32 = cpu.r32(0x68u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = 0x1fu32; cpu.push(v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  if cpu.zf { pc = 0x1114299b; continue; }
  pc = 0x11142941; continue;
 }
 0x11142941 => {
  cpu.push(0x11142946); f_111355e0(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11185238u32; cpu.push(v); }
  cpu.push(0x11142951); f_11161270(cpu);
  { let v: u32 = 0x11185238u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x11185257u32, v); }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11142a7e; continue; }
  pc = 0x11142973; continue;
 }
 0x11142973 => {
  { let v: u8 = cpu.r8(0x11185238u32.wrapping_add(cpu.edx)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = 0x11185238u32; cpu.edi = v; }
  { let v: u8 = (cpu.ecx as u8) ^ 0xa5u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x11185238u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.edx, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x11142973; continue; }
  pc = 0x11142996; continue;
 }
 0x11142996 => {
  pc = 0x11142a7e; continue;
 }
 0x1114299b => {
  cpu.push(0x111429a0); f_111355e0(cpu);
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x111429ab); f_11161270(cpu);
  { let v: u32 = 0x28u32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x3bu32.wrapping_add(cpu.esp), v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { cpu.sub32(cpu.ebp, cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x111429e2; continue; }
  pc = 0x111429c6; continue;
 }
 0x111429c6 => {
  { let v: u8 = cpu.r8(0x1cu32.wrapping_add(cpu.esp).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x11185238u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8) ^ 0xa5u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), (cpu.edx as u8)); }
  if !cpu.zf { pc = 0x111429de; continue; }
  pc = 0x111429d7; continue;
 }
 0x111429d7 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (cpu.sf != cpu.of) { pc = 0x111429c6; continue; }
  pc = 0x111429dc; continue;
 }
 0x111429dc => {
  pc = 0x111429e2; continue;
 }
 0x111429de => {
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (cpu.sf != cpu.of) { pc = 0x11142a09; continue; }
  pc = 0x111429e2; continue;
 }
 0x111429e2 => {
  { let v: u32 = 0x11185238u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.ebp, cpu.ecx); }
  if !cpu.zf { pc = 0x11142a09; continue; }
  pc = 0x111429f5; continue;
 }
 0x111429f5 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x140u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = 0xfu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  let t = cpu.r32(0x10u32.wrapping_add(cpu.edx)); cpu.push(0x11142a07); cpu.call(t);
  pc = 0x11142a7e; continue;
 }
 0x11142a09 => {
  { let v = 0x52bu32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x11142a15); f_1112de40(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v = 0x3009u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = v; }
  cpu.push(0x11142a23); f_11145760(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x28u32.wrapping_add(cpu.ebx)); cpu.push(0x11142a2c); cpu.call(t);
  { let v: u32 = 0xfa0u32; cpu.w32(0x54u32.wrapping_add(cpu.esi), v); }
  let t = cpu.r32(0x11175038u32); cpu.push(0x11142a39); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x50u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x12cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 0x11142a4b => {
  { let v = 0x52bu32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x11142a57); f_1112de40(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = 0x11184f74u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  let t = cpu.r32(0x2cu32.wrapping_add(cpu.edx)); cpu.push(0x11142a63); cpu.call(t);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x12cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 0x11142a74 => {
  { cpu.sub32(cpu.r32(0x58u32.wrapping_add(cpu.esi)), 0x1bu32); }
  if !cpu.zf { pc = 0x11142c2a; continue; }
  pc = 0x11142a7e; continue;
 }
 0x11142a7e => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.esi.wrapping_add(0xcu32); cpu.esi = v; }
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1eu32; cpu.push(v); }
  { let v: u32 = 0x111855d8u32; cpu.ecx = v; }
  cpu.push(0x11142a91); f_1112f150(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x12cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 0x11142aa2 => {
  { let v: u32 = cpu.r32(0x140u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub16(cpu.r16(0x16u32.wrapping_add(cpu.eax)), 0x4fdu16); }
  if !cpu.zf { pc = 0x11142c2a; continue; }
  pc = 0x11142ab5; continue;
 }
 0x11142ab5 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = 0x80000000u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x111855d0u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x664u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x660u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11142ad8); f_1112fd40(cpu);
  { let v: u32 = cpu.r32(0x111855d0u32); cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x664u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(0xffu32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r64(0x10u32.wrapping_add(cpu.esp)) as i64 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x11175168u32); cpu.set_st(0, v); }
  cpu.push(0x11142b03); f_11162158(cpu);
  { let v: u32 = cpu.r32(0x660u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx.wrapping_sub(0x1a5u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r64(0x10u32.wrapping_add(cpu.esp)) as i64 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x11175168u32); cpu.set_st(0, v); }
  cpu.push(0x11142b28); f_11162158(cpu);
  { let v: u32 = cpu.r32(0x111855d4u32); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1450u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  let t = cpu.r32(0x38u32.wrapping_add(cpu.edx)); cpu.push(0x11142b3c); cpu.call(t);
  { let v = 0xbf800000u32; cpu.push(v); }
  { let v = 0x3f800000u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x45u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { let v = 0xd4u32; cpu.push(v); }
  { let v = 0xbbu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  let t = cpu.r32(0x14u32.wrapping_add(cpu.eax)); cpu.push(0x11142b62); cpu.call(t);
  { let v = 0xbf800000u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = 0x3f800000u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0xbau32; cpu.push(v); }
  { let v = 0xd4u32; cpu.push(v); }
  { let v: u32 = cpu.esi.wrapping_add(0x45u32); cpu.esi = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x2cu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  let t = cpu.r32(0x14u32.wrapping_add(cpu.edx)); cpu.push(0x11142b89); cpu.call(t);
  { let v: u32 = cpu.r32(0x111855d4u32); cpu.ecx = v; }
  { let v = 0x1450u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  let t = cpu.r32(0x3cu32.wrapping_add(cpu.eax)); cpu.push(0x11142b99); cpu.call(t);
  { let v: u32 = cpu.r32(0x111855d4u32); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1451u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  let t = cpu.r32(0x38u32.wrapping_add(cpu.edx)); cpu.push(0x11142bab); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { let v = 0xbf800000u32; cpu.push(v); }
  { let v = 0x3f800000u32; cpu.push(v); }
  { let v: u32 = cpu.edi.wrapping_add(0xd4u32); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.esi.wrapping_sub(0x45u32); cpu.esi = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x45u32; cpu.push(v); }
  { let v = 0xd1u32; cpu.push(v); }
  { let v = 0xbbu32; cpu.push(v); }
  { let v = 0x2fu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  let t = cpu.r32(0x14u32.wrapping_add(cpu.eax)); cpu.push(0x11142bdb); cpu.call(t);
  { let v = 0xbf800000u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = 0x3f800000u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0xbau32; cpu.push(v); }
  { let v = 0xd2u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.esi.wrapping_add(0x45u32); cpu.esi = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  let t = cpu.r32(0x14u32.wrapping_add(cpu.edx)); cpu.push(0x11142c01); cpu.call(t);
  { let v: u32 = cpu.r32(0x111855d4u32); cpu.ecx = v; }
  { let v = 0x1451u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  let t = cpu.r32(0x3cu32.wrapping_add(cpu.eax)); cpu.push(0x11142c11); cpu.call(t);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x12cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 0x11142c22 => {
  { let v: u32 = 0x3u32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  pc = 0x11142c2a; continue;
 }
 0x11142c2a => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x12cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11142c70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11142c70); }
 let mut pc: u32 = 0x11142c70;
 loop { match pc {
 0x11142c70 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11146534(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11146534); }
 let mut pc: u32 = 0x11146534;
 loop { match pc {
 0x11146534 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = (cpu.eax as u8).wrapping_add(cpu.r8(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x5u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.pop(); }
  { cpu.pop(); }
  { cpu.pop(); }
  { cpu.pop(); }
  { cpu.pop(); }
  { cpu.push(0x2b); }
  { cpu.pop(); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  { let v: u32 = cpu.esp.wrapping_sub(0x110u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x84u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1114658b; continue; }
  pc = 0x11146563; continue;
 }
 0x11146563 => {
  let t = cpu.r32(0x11175038u32); cpu.push(0x11146569); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x50u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x80u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = 0xfa0u32; cpu.w32(0x54u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x11146581); f_11147060(cpu);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x110u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1114658b => {
  { let v: u32 = cpu.r32(0x11186a04u32); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x11186a04u32, v); }
  { let v: u32 = cpu.r32(0x88u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11146671; continue; }
  pc = 0x111465a6; continue;
 }
 0x111465a6 => {
  { let v: u32 = cpu.r32(0x111853d4u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11146671; continue; }
  pc = 0x111465b3; continue;
 }
 0x111465b3 => {
  { let v: u32 = cpu.r32(0x111826a8u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x111826b0u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x111826acu32); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u8 = cpu.r8(0x111826b4u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x3cu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x25u32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { cpu.stos(4, true); }
  { let v: u32 = cpu.r32(0x111855d4u32); cpu.ecx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { cpu.stos(2, false); }
  { cpu.stos(1, false); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = 0x100u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x2414u32; cpu.push(v); }
  let t = cpu.r32(0x44u32.wrapping_add(cpu.edx)); cpu.push(0x11146607); cpu.call(t);
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1acu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x5eu32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x111853ccu32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(0x11146626); cpu.call(t);
  { let v: u32 = 0xffd0ff00u32; cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x88u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0xff408000u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x14ceu32; cpu.push(v); }
  cpu.push(0x11146659); f_11145760(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11146664); f_11146ee0(cpu);
  { let v: u32 = 0x0u32; cpu.w32(0x11186a04u32, v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x111466df; continue;
 }
 0x11146671 => {
  { cpu.sub32(cpu.r32(0x11186a04u32), 0x3u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x111466df; continue; }
  pc = 0x1114667a; continue;
 }
 0x1114667a => {
  { let v = 0x4f6u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x11146686); f_1112de40(cpu);
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1acu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x14c9u32; cpu.push(v); }
  cpu.push(0x111466a3); f_11145760(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x111466b1); f_1116136e(cpu);
  { let v: u32 = 0xffffffe0u32; cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0xffffb020u32; cpu.eax = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x111466df); f_11146ee0(cpu);
  pc = 0x111466df; continue;
 }
 0x111466df => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x111466e6); f_11146730(cpu);
  let t = cpu.r32(0x11175038u32); cpu.push(0x111466ec); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x50u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0xfa0u32; cpu.w32(0x54u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x110u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11146550(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11146550); }
 let mut pc: u32 = 0x11146550;
 loop { match pc {
 0x11146550 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x110u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x84u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1114658b; continue; }
  pc = 0x11146563; continue;
 }
 0x11146563 => {
  let t = cpu.r32(0x11175038u32); cpu.push(0x11146569); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x50u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x80u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = 0xfa0u32; cpu.w32(0x54u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x11146581); f_11147060(cpu);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x110u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1114658b => {
  { let v: u32 = cpu.r32(0x11186a04u32); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x11186a04u32, v); }
  { let v: u32 = cpu.r32(0x88u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11146671; continue; }
  pc = 0x111465a6; continue;
 }
 0x111465a6 => {
  { let v: u32 = cpu.r32(0x111853d4u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11146671; continue; }
  pc = 0x111465b3; continue;
 }
 0x111465b3 => {
  { let v: u32 = cpu.r32(0x111826a8u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x111826b0u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x111826acu32); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u8 = cpu.r8(0x111826b4u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x3cu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x25u32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { cpu.stos(4, true); }
  { let v: u32 = cpu.r32(0x111855d4u32); cpu.ecx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { cpu.stos(2, false); }
  { cpu.stos(1, false); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = 0x100u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x2414u32; cpu.push(v); }
  let t = cpu.r32(0x44u32.wrapping_add(cpu.edx)); cpu.push(0x11146607); cpu.call(t);
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1acu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x5eu32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x111853ccu32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(0x11146626); cpu.call(t);
  { let v: u32 = 0xffd0ff00u32; cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x88u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0xff408000u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x14ceu32; cpu.push(v); }
  cpu.push(0x11146659); f_11145760(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11146664); f_11146ee0(cpu);
  { let v: u32 = 0x0u32; cpu.w32(0x11186a04u32, v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x111466df; continue;
 }
 0x11146671 => {
  { cpu.sub32(cpu.r32(0x11186a04u32), 0x3u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x111466df; continue; }
  pc = 0x1114667a; continue;
 }
 0x1114667a => {
  { let v = 0x4f6u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x11146686); f_1112de40(cpu);
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1acu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x14c9u32; cpu.push(v); }
  cpu.push(0x111466a3); f_11145760(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x111466b1); f_1116136e(cpu);
  { let v: u32 = 0xffffffe0u32; cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0xffffb020u32; cpu.eax = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x111466df); f_11146ee0(cpu);
  pc = 0x111466df; continue;
 }
 0x111466df => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x111466e6); f_11146730(cpu);
  let t = cpu.r32(0x11175038u32); cpu.push(0x111466ec); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x50u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0xfa0u32; cpu.w32(0x54u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x110u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111483e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111483e0); }
 let mut pc: u32 = 0x111483e0;
 loop { match pc {
 0x111483e0 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1))).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x2u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.add32(cpu.edx, cpu.r32(0x90909090u32.wrapping_add(cpu.eax))); cpu.edx = v; }
  {  }
  f_111483f0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11155fe0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11155fe0); }
 let mut pc: u32 = 0x11155fe0;
 loop { match pc {
 0x11155fe0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1acu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if cpu.zf { pc = 0x1115601f; continue; }
  pc = 0x11155ffb; continue;
 }
 0x11155ffb => {
  { let v: u32 = cpu.r32(0x5eu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if cpu.zf { pc = 0x1115601f; continue; }
  pc = 0x11156002; continue;
 }
 0x11156002 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if cpu.zf { pc = 0x1115600e; continue; }
  pc = 0x11156009; continue;
 }
 0x11156009 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x1115601f; continue; }
  pc = 0x1115600e; continue;
 }
 0x1115600e => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.ecx), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1115601f => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.ecx), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11156140(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11156140); }
 let mut pc: u32 = 0x11156140;
 loop { match pc {
 0x11156140 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.ebp = v; }
  { cpu.sub32(cpu.eax, 0x1fu32); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1115631f; continue; }
  pc = 0x11156160; continue;
 }
 0x11156160 => {
  { let v: u32 = cpu.xor32(cpu.ecx, cpu.ecx); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x1115633cu32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  pc = cpu.r32(0x11156328u32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x1115616f => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  let t = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.push(0x1115617b); cpu.call(t);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.esi & 0xfffffff3u32; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  let t = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.push(0x11156190); cpu.call(t);
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1acu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x111561f5; continue; }
  pc = 0x111561a0; continue;
 }
 0x111561a0 => {
  cpu.push(0x111561a5); f_11157280(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x111561f5; continue; }
  pc = 0x111561a9; continue;
 }
 0x111561a9 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x1acu32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x111561cc; continue; }
  pc = 0x111561b9; continue;
 }
 0x111561b9 => {
  { let v: u32 = cpu.r32(0x5eu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x111561cc; continue; }
  pc = 0x111561c0; continue;
 }
 0x111561c0 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x111561d6; continue; }
  pc = 0x111561c7; continue;
 }
 0x111561c7 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if cpu.zf { pc = 0x111561d6; continue; }
  pc = 0x111561cc; continue;
 }
 0x111561cc => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x111561d6 => {
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x111561dd); f_111563d0(cpu);
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebx); cpu.esi = v; }
  { let v: u32 = cpu.sub32(cpu.esp, 0x30u32); cpu.esp = v; }
  { let v: u32 = 0xcu32; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.edi = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x111561f5); f_111567f0(cpu);
  pc = 0x111561f5; continue;
 }
 0x111561f5 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x111561ff => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x29cu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.push(0x11156214); cpu.call(t);
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1115621b => {
  { cpu.and32(cpu.ebp, cpu.ebp); }
  if cpu.zf { pc = 0x11156226; continue; }
  pc = 0x1115621f; continue;
 }
 0x1115621f => {
  { let v: u32 = 0x11177d38u32; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11156226; continue;
 }
 0x11156226 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(0x1115622e); cpu.call(t);
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x194u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  let t = cpu.r32(0x14u32.wrapping_add(cpu.edx)); cpu.push(0x11156240); cpu.call(t);
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1115624a => {
  { let v: u16 = cpu.r16(0x18u32.wrapping_add(cpu.ebp)); cpu.edi = (cpu.edi & 0xffff0000) | v as u32; }
  { cpu.and16((cpu.edi as u16), (cpu.edi as u16)); }
  if cpu.zf { pc = 0x1115630d; continue; }
  pc = 0x11156257; continue;
 }
 0x11156257 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v: u32 = cpu.edi & 0xffffu32; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = 0x78u32.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edi.wrapping_mul(2)); cpu.ecx = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(2))), 0x0u16); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x11156307; continue; }
  pc = 0x11156280; continue;
 }
 0x11156280 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x1115628f; continue; }
  pc = 0x11156286; continue;
 }
 0x11156286 => {
  { let v: u16 = 0x0u16; cpu.w16(0xc8u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1115628f; continue;
 }
 0x1115628f => {
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.esi)), cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x111562f5; continue; }
  pc = 0x1115629d; continue;
 }
 0x1115629d => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x10u32); cpu.eax = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  if cpu.zf { pc = 0x111562df; continue; }
  pc = 0x111562aa; continue;
 }
 0x111562aa => {
  { let v: u32 = cpu.r32(0x11175030u32); cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.ebp; cpu.push(0x111562b3); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x1117505cu32); cpu.push(0x111562ba); cpu.call(t);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 1u32); cpu.eax = v; }
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.ebp; cpu.push(0x111562c8); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175060u32); cpu.push(0x111562cf); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175058u32); cpu.push(0x111562d6); cpu.call(t);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x111562f5; continue;
 }
 0x111562df => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  let t = cpu.r32(0x111750b0u32); cpu.push(0x111562eb); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175058u32); cpu.push(0x111562f2); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x111562f5; continue;
 }
 0x111562f5 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u16 = (cpu.edi as u16); cpu.w16(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esi), v); }
  pc = 0x11156307; continue;
 }
 0x11156307 => {
  { let v: u16 = 0x0u16; cpu.w16(0x18u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1115630d; continue;
 }
 0x1115630d => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.edx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x194u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  let t = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.push(0x1115631f); cpu.call(t);
  pc = 0x1115631f; continue;
 }
 0x1115631f => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11156360(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11156360); }
 let mut pc: u32 = 0x11156360;
 loop { match pc {
 0x11156360 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1acu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if cpu.zf { pc = 0x111563a3; continue; }
  pc = 0x1115637b; continue;
 }
 0x1115637b => {
  { let v: u32 = cpu.r32(0x5eu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if cpu.zf { pc = 0x111563a3; continue; }
  pc = 0x11156382; continue;
 }
 0x11156382 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if cpu.zf { pc = 0x1115638e; continue; }
  pc = 0x11156389; continue;
 }
 0x11156389 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x111563a3; continue; }
  pc = 0x1115638e; continue;
 }
 0x1115638e => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.ecx), v); }
  { let v: u16 = (cpu.edx as u16); cpu.w16(0x18u32.wrapping_add(cpu.ecx), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x111563a3 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.ecx), v); }
  { let v: u16 = (cpu.edx as u16); cpu.w16(0x18u32.wrapping_add(cpu.ecx), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1115a930(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1115a930); }
 let mut pc: u32 = 0x1115a930;
 loop { match pc {
 0x1115a930 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = cpu.edx & 0xffu32; cpu.edx = v; }
  { let v: u32 = 0xfffffff3u32.wrapping_add(cpu.edx); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x1cu32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1115aa39; continue; }
  pc = 0x1115a953; continue;
 }
 0x1115a953 => {
  { let v: u32 = cpu.xor32(cpu.edx, cpu.edx); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x1115aa74u32.wrapping_add(cpu.ecx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  pc = cpu.r32(0x1115aa40u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x1115a962 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1115a96e); f_11153310(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 0x1115a977 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1115a981); f_11153690(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 0x1115a98a => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1115a990); f_111521e0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 0x1115a999 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1115a9a4); f_111536d0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 0x1115a9ad => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1115a9b8); f_11153780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 0x1115a9c1 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1115a9cc); f_11153790(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 0x1115a9d5 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1115a9db); f_11152070(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 0x1115a9e4 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1115a9ef); f_11153010(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 0x1115a9f8 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1115aa03); f_11151f00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 0x1115aa0c => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1115aa12); f_11151ef0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 0x1115aa1b => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x1115aa22); f_11153950(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 0x1115aa2b => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1115aa36); f_11153980(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1115aa39; continue;
 }
 0x1115aa39 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1115aaa0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1115aaa0); }
 let mut pc: u32 = 0x1115aaa0;
 loop { match pc {
 0x1115aaa0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1115aac1; continue; }
  pc = 0x1115aaa8; continue;
 }
 0x1115aaa8 => {
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.eax)), 0x2u16); }
  if !cpu.zf { pc = 0x1115aac1; continue; }
  pc = 0x1115aaae; continue;
 }
 0x1115aaae => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1115aac1; continue; }
  pc = 0x1115aab6; continue;
 }
 0x1115aab6 => {
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.eax)), 0x2u16); }
  if !cpu.zf { pc = 0x1115aac1; continue; }
  pc = 0x1115aabc; continue;
 }
 0x1115aabc => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 0x1115aac1 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1115c1d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1115c1d0); }
 let mut pc: u32 = 0x1115c1d0;
 loop { match pc {
 0x1115c1d0 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1acu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4eu32.wrapping_add(cpu.edx)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx & 0xffu32; cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.r32(0x8u32.wrapping_add(cpu.esi))); }
  if (cpu.sf == cpu.of) { pc = 0x1115c212; continue; }
  pc = 0x1115c1f1; continue;
 }
 0x1115c1f1 => {
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 6u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.edx); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(2)); cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), 0x0u32); }
  if cpu.zf { pc = 0x1115c212; continue; }
  pc = 0x1115c208; continue;
 }
 0x1115c208 => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x1115c212; continue; }
  pc = 0x1115c20c; continue;
 }
 0x1115c20c => {
  { let v: u32 = cpu.r32(0x7d9u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  pc = 0x1115c212; continue;
 }
 0x1115c212 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116142a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116142a); }
 let mut pc: u32 = 0x1116142a;
 loop { match pc {
 0x1116142a => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u8 = cpu.and8((cpu.eax as u8), 0xfdu8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11161586(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11161586); }
 let mut pc: u32 = 0x11161586;
 loop { match pc {
 0x11161586 => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x111615a3; continue; }
  pc = 0x1116158c; continue;
 }
 0x1116158c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  pc = 0x111615ac; continue;
 }
 0x111615a3 => {
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  pc = 0x111615ac; continue;
 }
 0x111615ac => {
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111616bc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111616bc); }
 let mut pc: u32 = 0x111616bc;
 loop { match pc {
 0x111616bc => {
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
pub fn f_1116450f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116450f); }
 let mut pc: u32 = 0x1116450f;
 loop { match pc {
 0x1116450f => {
  { let v = cpu.st(0); cpu.wf80(0xffffff62u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf80(0xffffff62u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { cpu.and8(cpu.r8(0xffffff69u32.wrapping_add(cpu.ebp)), 0x40u8); }
  if cpu.zf { pc = 0x1116452d; continue; }
  pc = 0x11164524; continue;
 }
 0x11164524 => {
  { let v: u8 = 0x7u8; cpu.w8(0xffffff70u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11164534; continue;
 }
 0x1116452d => {
  { let v: u8 = 0x1u8; cpu.w8(0xffffff70u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11164534; continue;
 }
 0x11164534 => {
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116616c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116616c); }
 let mut pc: u32 = 0x1116616c;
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
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111683df(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111683df); }
 let mut pc: u32 = 0x111683df;
 loop { match pc {
 0x111683df => {
  { let v = cpu.st(0) / cpu.st(0); cpu.set_st(0, v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111683ea(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111683ea); }
 let mut pc: u32 = 0x111683ea;
 loop { match pc {
 0x111683ea => {
  { let v = cpu.st(0) / cpu.st(0); cpu.set_st(0, v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11168423(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11168423); }
 let mut pc: u32 = 0x11168423;
 loop { match pc {
 0x11168423 => {
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1116842f); f_111682b0(cpu);
  { let v = cpu.rf80(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116843e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116843e); }
 let mut pc: u32 = 0x1116843e;
 loop { match pc {
 0x1116843e => {
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11168452); f_111682b0(cpu);
  { let v = cpu.rf80(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111684b3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111684b3); }
 let mut pc: u32 = 0x111684b3;
 loop { match pc {
 0x111684b3 => {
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
pub fn f_111684d2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111684d2); }
 let mut pc: u32 = 0x111684d2;
 loop { match pc {
 0x111684d2 => {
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
pub fn f_11168557(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11168557); }
 let mut pc: u32 = 0x11168557;
 loop { match pc {
 0x11168557 => {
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
pub fn f_11168576(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11168576); }
 let mut pc: u32 = 0x11168576;
 loop { match pc {
 0x11168576 => {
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
pub fn f_111685fb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111685fb); }
 let mut pc: u32 = 0x111685fb;
 loop { match pc {
 0x111685fb => {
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
pub fn f_1116861a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116861a); }
 let mut pc: u32 = 0x1116861a;
 loop { match pc {
 0x1116861a => {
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
