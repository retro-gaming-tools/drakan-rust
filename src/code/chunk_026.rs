#![allow(warnings)]
use recomp_runtime::Cpu;
use super::*;

pub fn f_111727fe(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111727fe); }
 let mut pc: u32 = 0x111727fe;
 loop { match pc {
 0x111727fe => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x3eu32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172809(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172809); }
 let mut pc: u32 = 0x11172809;
 loop { match pc {
 0x11172809 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172811(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172811); }
 let mut pc: u32 = 0x11172811;
 loop { match pc {
 0x11172811 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172819(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172819); }
 let mut pc: u32 = 0x11172819;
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
 0x11172819 => {
  { let v: u32 = 0x1117b930u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172830(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172830); }
 let mut pc: u32 = 0x11172830;
 loop { match pc {
 0x11172830 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1117283d); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172841(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172841); }
 let mut pc: u32 = 0x11172841;
 loop { match pc {
 0x11172841 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x3au32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117284c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117284c); }
 let mut pc: u32 = 0x1117284c;
 loop { match pc {
 0x1117284c => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x40u32); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172857(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172857); }
 let mut pc: u32 = 0x11172857;
 loop { match pc {
 0x11172857 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_110c5480(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117285f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117285f); }
 let mut pc: u32 = 0x1117285f;
 loop { match pc {
 0x1117285f => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x1cau32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117286d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117286d); }
 let mut pc: u32 = 0x1117286d;
 loop { match pc {
 0x1117286d => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x1d6u32); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117287b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117287b); }
 let mut pc: u32 = 0x1117287b;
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
 0x1117287b => {
  { let v: u32 = 0x1117b980u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172890(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172890); }
 let mut pc: u32 = 0x11172890;
 loop { match pc {
 0x11172890 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_110c5480(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172898(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172898); }
 let mut pc: u32 = 0x11172898;
 loop { match pc {
 0x11172898 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x1cau32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111728a6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111728a6); }
 let mut pc: u32 = 0x111728a6;
 loop { match pc {
 0x111728a6 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x1d6u32); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111728b4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111728b4); }
 let mut pc: u32 = 0x111728b4;
 loop { match pc {
 0x111728b4 => {
  { let v = 0x1101cf50u32; cpu.push(v); }
  { let v = 0x3u32; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0x1d8u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x111728cb); f_11162c62(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111728cc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111728cc); }
 let mut pc: u32 = 0x111728cc;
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
 0x111728cc => {
  { let v: u32 = 0x1117b9d0u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111728e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111728e0); }
 let mut pc: u32 = 0x111728e0;
 loop { match pc {
 0x111728e0 => {
  { let v: u32 = 0xffffff84u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11012240(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111728e8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111728e8); }
 let mut pc: u32 = 0x111728e8;
 loop { match pc {
 0x111728e8 => {
  { let v: u32 = cpu.r32(0xffffff80u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x4u32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111728f3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111728f3); }
 let mut pc: u32 = 0x111728f3;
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
 0x111728f3 => {
  { let v: u32 = 0x1117ba10u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172900(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172900); }
 let mut pc: u32 = 0x11172900;
 loop { match pc {
 0x110e3d00 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11185664u32); cpu.edx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.sub32(cpu.edx, cpu.ebx); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110e3d5f; continue; }
  pc = 0x110e3d17; continue;
 }
 0x110e3d17 => {
  { cpu.sub32(cpu.r32(0x1acu32.wrapping_add(cpu.edx)), cpu.ebx); }
  if cpu.zf { pc = 0x110e3d5f; continue; }
  pc = 0x110e3d1f; continue;
 }
 0x110e3d1f => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0xdu32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xeu32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = cpu.r16(0xau32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110e3da9; continue; }
  pc = 0x110e3d32; continue;
 }
 0x110e3d32 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = 0x78u32.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x110e3da5; continue; }
  pc = 0x110e3d57; continue;
 }
 0x110e3d57 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x110e3d99; continue; }
  pc = 0x110e3d5d; continue;
 }
 0x110e3d5d => {
  pc = 0x110e3d92; continue;
 }
 0x110e3d5f => {
  { let v: u16 = cpu.r16(0xau32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110e3da9; continue; }
  pc = 0x110e3d68; continue;
 }
 0x110e3d68 => {
  { let v: u32 = cpu.edx.wrapping_add(0x78u32); cpu.edx = v; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110e3da5; continue; }
  pc = 0x110e3d70; continue;
 }
 0x110e3d70 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x110e3da5; continue; }
  pc = 0x110e3d8c; continue;
 }
 0x110e3d8c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x110e3d99; continue; }
  pc = 0x110e3d92; continue;
 }
 0x110e3d92 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xc8u32.wrapping_add(cpu.esi), v); }
  pc = 0x110e3d99; continue;
 }
 0x110e3d99 => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.edx); cpu.ecx = v; }
  cpu.push(0x110e3da5); f_11003d70(cpu);
  pc = 0x110e3da5; continue;
 }
 0x110e3da5 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xau32.wrapping_add(cpu.ebp), v); }
  pc = 0x110e3da9; continue;
 }
 0x110e3da9 => {
  { let v: u16 = cpu.r16(0xau32.wrapping_add(cpu.ebp)); cpu.edi = (cpu.edi & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.edi as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110e3e5e; continue; }
  pc = 0x110e3db6; continue;
 }
 0x110e3db6 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v: u32 = cpu.edi & 0xffffu32; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = 0x78u32.wrapping_add(cpu.ecx); cpu.esi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edi.wrapping_mul(2)); cpu.edx = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x110e3e5a; continue; }
  pc = 0x110e3ddb; continue;
 }
 0x110e3ddb => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x110e3de8; continue; }
  pc = 0x110e3de1; continue;
 }
 0x110e3de1 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xc8u32.wrapping_add(cpu.ecx), v); }
  pc = 0x110e3de8; continue;
 }
 0x110e3de8 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.esi)), cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110e3e48; continue; }
  pc = 0x110e3df2; continue;
 }
 0x110e3df2 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x10u32); cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  if cpu.zf { pc = 0x110e3e34; continue; }
  pc = 0x110e3dff; continue;
 }
 0x110e3dff => {
  { let v: u32 = cpu.r32(0x11175030u32); cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.ebp; cpu.push(0x110e3e08); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x1117505cu32); cpu.push(0x110e3e0f); cpu.call(t);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 1u32); cpu.ecx = v; }
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.ebp; cpu.push(0x110e3e1d); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175060u32); cpu.push(0x110e3e24); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175058u32); cpu.push(0x110e3e2b); cpu.call(t);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x110e3e48; continue;
 }
 0x110e3e34 => {
  { let v: u32 = cpu.add32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x111750b0u32); cpu.push(0x110e3e3e); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175058u32); cpu.push(0x110e3e45); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x110e3e48; continue;
 }
 0x110e3e48 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u16 = (cpu.edi as u16); cpu.w16(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(2)), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esi), v); }
  pc = 0x110e3e5a; continue;
 }
 0x110e3e5a => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xau32.wrapping_add(cpu.ebp), v); }
  pc = 0x110e3e5e; continue;
 }
 0x110e3e5e => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11172900 => {
  { let v: u32 = 0xffffff50u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x110e3d00; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117290b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117290b); }
 let mut pc: u32 = 0x1117290b;
 loop { match pc {
 0x1117290b => {
  { let v: u32 = cpu.r32(0xffffff40u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172916(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172916); }
 let mut pc: u32 = 0x11172916;
 loop { match pc {
 0x11172916 => {
  { let v: u32 = 0xffffff5au32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172921(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172921); }
 let mut pc: u32 = 0x11172921;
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
 0x11172921 => {
  { let v: u32 = 0xffffff50u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x1102bba0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117292c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117292c); }
 let mut pc: u32 = 0x1117292c;
 loop { match pc {
 0x1117292c => {
  { let v: u32 = cpu.r32(0xffffff40u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172937(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172937); }
 let mut pc: u32 = 0x11172937;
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
 0x11172937 => {
  { let v: u32 = 0x1117ba40u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172950(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172950); }
 let mut pc: u32 = 0x11172950;
 loop { match pc {
 0x11172950 => {
  { let v: u32 = 0xffffff70u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117295b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117295b); }
 let mut pc: u32 = 0x1117295b;
 loop { match pc {
 0x1117295b => {
  { let v: u32 = 0xffffff78u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172966(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172966); }
 let mut pc: u32 = 0x11172966;
 loop { match pc {
 0x11172966 => {
  { let v: u32 = 0xffffff70u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034f60(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172971(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172971); }
 let mut pc: u32 = 0x11172971;
 loop { match pc {
 0x11172971 => {
  { let v: u32 = 0xffffff80u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172979(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172979); }
 let mut pc: u32 = 0x11172979;
 loop { match pc {
 0x11172979 => {
  { let v: u32 = 0xffffff88u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172981(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172981); }
 let mut pc: u32 = 0x11172981;
 loop { match pc {
 0x11172981 => {
  { let v: u32 = 0xffffff80u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034f60(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172989(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172989); }
 let mut pc: u32 = 0x11172989;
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
 0x11172989 => {
  { let v: u32 = 0x1117ba88u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111729a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111729a0); }
 let mut pc: u32 = 0x111729a0;
 loop { match pc {
 0x1102d050 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.edx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.sub32(cpu.edx, cpu.ebx); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  if cpu.zf { pc = 0x1102d0a9; continue; }
  pc = 0x1102d061; continue;
 }
 0x1102d061 => {
  { cpu.sub32(cpu.r32(0x1acu32.wrapping_add(cpu.edx)), cpu.ebx); }
  if cpu.zf { pc = 0x1102d0a9; continue; }
  pc = 0x1102d069; continue;
 }
 0x1102d069 => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x5u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x6u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1102d0f3; continue; }
  pc = 0x1102d07c; continue;
 }
 0x1102d07c => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = 0x78u32.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x1102d0ef; continue; }
  pc = 0x1102d0a1; continue;
 }
 0x1102d0a1 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x1102d0e3; continue; }
  pc = 0x1102d0a7; continue;
 }
 0x1102d0a7 => {
  pc = 0x1102d0dc; continue;
 }
 0x1102d0a9 => {
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1102d0f3; continue; }
  pc = 0x1102d0b2; continue;
 }
 0x1102d0b2 => {
  { let v: u32 = cpu.edx.wrapping_add(0x78u32); cpu.edx = v; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1102d0ef; continue; }
  pc = 0x1102d0ba; continue;
 }
 0x1102d0ba => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x1102d0ef; continue; }
  pc = 0x1102d0d6; continue;
 }
 0x1102d0d6 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x1102d0e3; continue; }
  pc = 0x1102d0dc; continue;
 }
 0x1102d0dc => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xc8u32.wrapping_add(cpu.edi), v); }
  pc = 0x1102d0e3; continue;
 }
 0x1102d0e3 => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.edx); cpu.ecx = v; }
  cpu.push(0x1102d0ef); f_11003d70(cpu);
  pc = 0x1102d0ef; continue;
 }
 0x1102d0ef => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x2u32.wrapping_add(cpu.esi), v); }
  pc = 0x1102d0f3; continue;
 }
 0x1102d0f3 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x1102d121; continue; }
  pc = 0x1102d0fd; continue;
 }
 0x1102d0fd => {
  { cpu.sub32(cpu.r32(0x1acu32.wrapping_add(cpu.ecx)), cpu.ebx); }
  if cpu.zf { pc = 0x1102d121; continue; }
  pc = 0x1102d105; continue;
 }
 0x1102d105 => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x5u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x6u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1102d137; continue; }
  pc = 0x1102d118; continue;
 }
 0x1102d118 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x1102d12b; continue;
 }
 0x1102d121 => {
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1102d137; continue; }
  pc = 0x1102d12a; continue;
 }
 0x1102d12a => {
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x1102d12b; continue;
 }
 0x1102d12b => {
  { let v: u32 = cpu.ecx.wrapping_add(0x78u32); cpu.ecx = v; }
  cpu.push(0x1102d133); f_1100ecc0(cpu);
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x2u32.wrapping_add(cpu.esi), v); }
  pc = 0x1102d137; continue;
 }
 0x1102d137 => {
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1102d187; continue; }
  pc = 0x1102d140; continue;
 }
 0x1102d140 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x78u32); cpu.edx = v; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1102d183; continue; }
  pc = 0x1102d14e; continue;
 }
 0x1102d14e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x1102d183; continue; }
  pc = 0x1102d16a; continue;
 }
 0x1102d16a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x1102d177; continue; }
  pc = 0x1102d170; continue;
 }
 0x1102d170 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xc8u32.wrapping_add(cpu.edi), v); }
  pc = 0x1102d177; continue;
 }
 0x1102d177 => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.edx); cpu.ecx = v; }
  cpu.push(0x1102d183); f_11003d70(cpu);
  pc = 0x1102d183; continue;
 }
 0x1102d183 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x2u32.wrapping_add(cpu.esi), v); }
  pc = 0x1102d187; continue;
 }
 0x1102d187 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x111729a0 => {
  { let v: u32 = 0xffffff70u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x1102d050; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111729ab(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111729ab); }
 let mut pc: u32 = 0x111729ab;
 loop { match pc {
 0x111729ab => {
  { let v: u32 = 0xffffff20u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111729b6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111729b6); }
 let mut pc: u32 = 0x111729b6;
 loop { match pc {
 0x111729b6 => {
  { let v: u32 = 0xffffff28u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111729c1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111729c1); }
 let mut pc: u32 = 0x111729c1;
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
 0x111729c1 => {
  { let v: u32 = 0xffffff20u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x110a03a0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111729cc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111729cc); }
 let mut pc: u32 = 0x111729cc;
 loop { match pc {
 0x111729cc => {
  { let v: u32 = 0xffffff34u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111729d7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111729d7); }
 let mut pc: u32 = 0x111729d7;
 loop { match pc {
 0x111729d7 => {
  { let v: u32 = 0xffffff4au32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111729e2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111729e2); }
 let mut pc: u32 = 0x111729e2;
 loop { match pc {
 0x111729e2 => {
  { let v: u32 = 0xffffff50u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111729ed(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111729ed); }
 let mut pc: u32 = 0x111729ed;
 loop { match pc {
 0x111729ed => {
  { let v: u32 = 0xffffff34u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1109c150(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111729f8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111729f8); }
 let mut pc: u32 = 0x111729f8;
 loop { match pc {
 0x111729f8 => {
  { let v: u32 = 0xffffff34u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172a03(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172a03); }
 let mut pc: u32 = 0x11172a03;
 loop { match pc {
 0x11172a03 => {
  { let v: u32 = 0xffffff4au32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172a0e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172a0e); }
 let mut pc: u32 = 0x11172a0e;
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
 0x11172a0e => {
  { let v: u32 = 0x1117bad8u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172a20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172a20); }
 let mut pc: u32 = 0x11172a20;
 loop { match pc {
 0x11172a20 => {
  { let v: u32 = 0xffffff6au32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172a2b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172a2b); }
 let mut pc: u32 = 0x11172a2b;
 loop { match pc {
 0x11172a2b => {
  { let v: u32 = 0xffffff68u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172a36(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172a36); }
 let mut pc: u32 = 0x11172a36;
 loop { match pc {
 0x11172a36 => {
  { let v: u32 = 0xffffff7eu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172a41(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172a41); }
 let mut pc: u32 = 0x11172a41;
 loop { match pc {
 0x11172a41 => {
  { let v: u32 = 0xffffff84u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172a49(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172a49); }
 let mut pc: u32 = 0x11172a49;
 loop { match pc {
 0x11172a49 => {
  { let v: u32 = 0xffffff68u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1109c150(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172a54(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172a54); }
 let mut pc: u32 = 0x11172a54;
 loop { match pc {
 0x11172a54 => {
  { let v: u32 = 0xffffff68u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172a5f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172a5f); }
 let mut pc: u32 = 0x11172a5f;
 loop { match pc {
 0x11172a5f => {
  { let v: u32 = 0xffffff7eu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172a6a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172a6a); }
 let mut pc: u32 = 0x11172a6a;
 loop { match pc {
 0x11172a6a => {
  { let v: u32 = 0xffffff84u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172a72(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172a72); }
 let mut pc: u32 = 0x11172a72;
 loop { match pc {
 0x11035750 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = 0x16u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  if cpu.zf { pc = 0x11035786; continue; }
  pc = 0x11035764; continue;
 }
 0x11035764 => {
  { cpu.sub32(cpu.r32(0x1acu32.wrapping_add(cpu.eax)), cpu.ebx); }
  if cpu.zf { pc = 0x11035786; continue; }
  pc = 0x1103576c; continue;
 }
 0x1103576c => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.edi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1103579a; continue; }
  pc = 0x1103577e; continue;
 }
 0x1103577e => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  pc = 0x1103578f; continue;
 }
 0x11035786 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1103579f; continue; }
  pc = 0x1103578e; continue;
 }
 0x1103578e => {
  { let v = cpu.ecx; cpu.push(v); }
  pc = 0x1103578f; continue;
 }
 0x1103578f => {
  { let v: u32 = 0x78u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  cpu.push(0x11035797); f_1100ecc0(cpu);
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x1103579a; continue;
 }
 0x1103579a => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  pc = 0x1103579f; continue;
 }
 0x1103579f => {
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.ebp); cpu.esi = v; }
  if cpu.zf { pc = 0x110357cc; continue; }
  pc = 0x110357a6; continue;
 }
 0x110357a6 => {
  { cpu.sub32(cpu.r32(0x1acu32.wrapping_add(cpu.eax)), cpu.ebx); }
  if cpu.zf { pc = 0x110357cc; continue; }
  pc = 0x110357ae; continue;
 }
 0x110357ae => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x2u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x3u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110357e0; continue; }
  pc = 0x110357c0; continue;
 }
 0x110357c0 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x78u32); cpu.ecx = v; }
  pc = 0x110357d8; continue;
 }
 0x110357cc => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110357e5; continue; }
  pc = 0x110357d4; continue;
 }
 0x110357d4 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x78u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  pc = 0x110357d8; continue;
 }
 0x110357d8 => {
  cpu.push(0x110357dd); f_1100ecc0(cpu);
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x110357e0; continue;
 }
 0x110357e0 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  pc = 0x110357e5; continue;
 }
 0x110357e5 => {
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x110357fb; continue; }
  pc = 0x110357e9; continue;
 }
 0x110357e9 => {
  { cpu.sub32(cpu.r32(0x1acu32.wrapping_add(cpu.eax)), cpu.ebx); }
  if cpu.zf { pc = 0x110357fb; continue; }
  pc = 0x110357f1; continue;
 }
 0x110357f1 => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x2u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x3u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x4u32.wrapping_add(cpu.esi), v); }
  pc = 0x110357fb; continue;
 }
 0x110357fb => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x11035802); f_1101cf50(cpu);
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1103581c; continue; }
  pc = 0x1103580a; continue;
 }
 0x1103580a => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x78u32.wrapping_add(cpu.edx); cpu.ecx = v; }
  cpu.push(0x11035819); f_1100ecc0(cpu);
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x1103581c; continue;
 }
 0x1103581c => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x11035837; continue; }
  pc = 0x11035825; continue;
 }
 0x11035825 => {
  { cpu.sub32(cpu.r32(0x1acu32.wrapping_add(cpu.eax)), cpu.ebx); }
  if cpu.zf { pc = 0x11035837; continue; }
  pc = 0x1103582d; continue;
 }
 0x1103582d => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x4u32.wrapping_add(cpu.edi), v); }
  pc = 0x11035837; continue;
 }
 0x11035837 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x1103583e); f_1101cf50(cpu);
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.edi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x11035857; continue; }
  pc = 0x11035846; continue;
 }
 0x11035846 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v: u32 = 0x78u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  cpu.push(0x11035854); f_1100ecc0(cpu);
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x11035857; continue;
 }
 0x11035857 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v: u32 = 0x2u32.wrapping_add(cpu.ebp); cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x11035875; continue; }
  pc = 0x11035863; continue;
 }
 0x11035863 => {
  { cpu.sub32(cpu.r32(0x1acu32.wrapping_add(cpu.eax)), cpu.ebx); }
  if cpu.zf { pc = 0x11035875; continue; }
  pc = 0x1103586b; continue;
 }
 0x1103586b => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x2u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x3u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x4u32.wrapping_add(cpu.esi), v); }
  pc = 0x11035875; continue;
 }
 0x11035875 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x1103587c); f_1101cf50(cpu);
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x11035883); f_11028d50(cpu);
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x1103588a); f_1101cf50(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11172a72 => {
  { let v: u32 = 0xffffff8cu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x11035750; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172a7a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172a7a); }
 let mut pc: u32 = 0x11172a7a;
 loop { match pc {
 0x11172a7a => {
  { let v: u32 = 0xffffff8cu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172a82(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172a82); }
 let mut pc: u32 = 0x11172a82;
 loop { match pc {
 0x11172a82 => {
  { let v: u32 = 0xffffffa2u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172a8a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172a8a); }
 let mut pc: u32 = 0x11172a8a;
 loop { match pc {
 0x11172a8a => {
  { let v: u32 = 0xffffffa8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172a92(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172a92); }
 let mut pc: u32 = 0x11172a92;
 loop { match pc {
 0x11172a92 => {
  { let v: u32 = cpu.r32(0xffffffc0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172a9a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172a9a); }
 let mut pc: u32 = 0x11172a9a;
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
 0x11172a9a => {
  { let v: u32 = 0x1117bb48u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172ab0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172ab0); }
 let mut pc: u32 = 0x11172ab0;
 loop { match pc {
 0x11172ab0 => {
  { let v: u32 = 0xffffff84u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d430(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172ab8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172ab8); }
 let mut pc: u32 = 0x11172ab8;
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
 0x11172ab8 => {
  { let v: u32 = 0x1117bbd0u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172ad0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172ad0); }
 let mut pc: u32 = 0x11172ad0;
 loop { match pc {
 0x11172ad0 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101dec0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172ad8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172ad8); }
 let mut pc: u32 = 0x11172ad8;
 loop { match pc {
 0x1101e110 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u16 = cpu.r16(0x10u32.wrapping_add(cpu.ebx)); cpu.edi = (cpu.edi & 0xffff0000) | v as u32; }
  { cpu.and16((cpu.edi as u16), (cpu.edi as u16)); }
  if cpu.zf { pc = 0x1101e1de; continue; }
  pc = 0x1101e126; continue;
 }
 0x1101e126 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.edi & 0xffffu32; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = 0x78u32.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edi.wrapping_mul(2)); cpu.ecx = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(2))), 0x0u16); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x1101e1d7; continue; }
  pc = 0x1101e150; continue;
 }
 0x1101e150 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x1101e15f; continue; }
  pc = 0x1101e156; continue;
 }
 0x1101e156 => {
  { let v: u16 = 0x0u16; cpu.w16(0xc8u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1101e15f; continue;
 }
 0x1101e15f => {
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.esi)), cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1101e1c5; continue; }
  pc = 0x1101e16d; continue;
 }
 0x1101e16d => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x10u32); cpu.eax = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  if cpu.zf { pc = 0x1101e1af; continue; }
  pc = 0x1101e17a; continue;
 }
 0x1101e17a => {
  { let v: u32 = cpu.r32(0x11175030u32); cpu.ebx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x1101e183); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x1117505cu32); cpu.push(0x1101e18a); cpu.call(t);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 1u32); cpu.eax = v; }
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x1101e198); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175060u32); cpu.push(0x1101e19f); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175058u32); cpu.push(0x1101e1a6); cpu.call(t);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x1101e1c5; continue;
 }
 0x1101e1af => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  let t = cpu.r32(0x111750b0u32); cpu.push(0x1101e1bb); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175058u32); cpu.push(0x1101e1c2); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x1101e1c5; continue;
 }
 0x1101e1c5 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u16 = (cpu.edi as u16); cpu.w16(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esi), v); }
  pc = 0x1101e1d7; continue;
 }
 0x1101e1d7 => {
  { let v: u16 = 0x0u16; cpu.w16(0x10u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x1101e1de; continue;
 }
 0x1101e1de => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11172ad8 => {
  { cpu.sub32(cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11172af0; continue; }
  pc = 0x11172ae2; continue;
 }
 0x11172ae2 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x11172af7; continue;
 }
 0x11172af0 => {
  { let v: u32 = 0x0u32; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x11172af7; continue;
 }
 0x11172af7 => {
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  pc = 0x1101e110; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172aff(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172aff); }
 let mut pc: u32 = 0x11172aff;
 loop { match pc {
 0x11172aff => {
  { cpu.sub32(cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11172b17; continue; }
  pc = 0x11172b09; continue;
 }
 0x11172b09 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0x16u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11172b1e; continue;
 }
 0x11172b17 => {
  { let v: u32 = 0x0u32; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11172b1e; continue;
 }
 0x11172b1e => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101d7c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172b26(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172b26); }
 let mut pc: u32 = 0x11172b26;
 loop { match pc {
 0x11172b26 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x1e8u32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172b34(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172b34); }
 let mut pc: u32 = 0x11172b34;
 loop { match pc {
 0x11172b34 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172b3c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172b3c); }
 let mut pc: u32 = 0x11172b3c;
 loop { match pc {
 0x11172b3c => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_11021970(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172b44(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172b44); }
 let mut pc: u32 = 0x11172b44;
 loop { match pc {
 0x1101e110 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u16 = cpu.r16(0x10u32.wrapping_add(cpu.ebx)); cpu.edi = (cpu.edi & 0xffff0000) | v as u32; }
  { cpu.and16((cpu.edi as u16), (cpu.edi as u16)); }
  if cpu.zf { pc = 0x1101e1de; continue; }
  pc = 0x1101e126; continue;
 }
 0x1101e126 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.edi & 0xffffu32; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = 0x78u32.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edi.wrapping_mul(2)); cpu.ecx = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(2))), 0x0u16); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x1101e1d7; continue; }
  pc = 0x1101e150; continue;
 }
 0x1101e150 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x1101e15f; continue; }
  pc = 0x1101e156; continue;
 }
 0x1101e156 => {
  { let v: u16 = 0x0u16; cpu.w16(0xc8u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1101e15f; continue;
 }
 0x1101e15f => {
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.esi)), cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1101e1c5; continue; }
  pc = 0x1101e16d; continue;
 }
 0x1101e16d => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x10u32); cpu.eax = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  if cpu.zf { pc = 0x1101e1af; continue; }
  pc = 0x1101e17a; continue;
 }
 0x1101e17a => {
  { let v: u32 = cpu.r32(0x11175030u32); cpu.ebx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x1101e183); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x1117505cu32); cpu.push(0x1101e18a); cpu.call(t);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 1u32); cpu.eax = v; }
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x1101e198); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175060u32); cpu.push(0x1101e19f); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175058u32); cpu.push(0x1101e1a6); cpu.call(t);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x1101e1c5; continue;
 }
 0x1101e1af => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  let t = cpu.r32(0x111750b0u32); cpu.push(0x1101e1bb); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175058u32); cpu.push(0x1101e1c2); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x1101e1c5; continue;
 }
 0x1101e1c5 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u16 = (cpu.edi as u16); cpu.w16(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esi), v); }
  pc = 0x1101e1d7; continue;
 }
 0x1101e1d7 => {
  { let v: u16 = 0x0u16; cpu.w16(0x10u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x1101e1de; continue;
 }
 0x1101e1de => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11172b44 => {
  { cpu.sub32(cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11172b5c; continue; }
  pc = 0x11172b4e; continue;
 }
 0x11172b4e => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffc0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11172b63; continue;
 }
 0x11172b5c => {
  { let v: u32 = 0x0u32; cpu.w32(0xffffffc0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11172b63; continue;
 }
 0x11172b63 => {
  { let v: u32 = cpu.r32(0xffffffc0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  pc = 0x1101e110; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172b6b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172b6b); }
 let mut pc: u32 = 0x11172b6b;
 loop { match pc {
 0x11172b6b => {
  { cpu.sub32(cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11172b83; continue; }
  pc = 0x11172b75; continue;
 }
 0x11172b75 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0x16u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11172b8a; continue;
 }
 0x11172b83 => {
  { let v: u32 = 0x0u32; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11172b8a; continue;
 }
 0x11172b8a => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101d7c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172b92(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172b92); }
 let mut pc: u32 = 0x11172b92;
 loop { match pc {
 0x11172b92 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x1e8u32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172ba0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172ba0); }
 let mut pc: u32 = 0x11172ba0;
 loop { match pc {
 0x11172ba0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172ba8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172ba8); }
 let mut pc: u32 = 0x11172ba8;
 loop { match pc {
 0x11172ba8 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_11021970(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172bb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172bb0); }
 let mut pc: u32 = 0x11172bb0;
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
 0x11172bb0 => {
  { let v: u32 = 0x1117bbf8u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172bc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172bc0); }
 let mut pc: u32 = 0x11172bc0;
 loop { match pc {
 0x11172bc0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11172bcd); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172bd1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172bd1); }
 let mut pc: u32 = 0x11172bd1;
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
 0x11172bd1 => {
  { let v: u32 = 0x1117bc70u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172be0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172be0); }
 let mut pc: u32 = 0x11172be0;
 loop { match pc {
 0x11172be0 => {
  { let v: u32 = 0xffffff78u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11012240(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172beb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172beb); }
 let mut pc: u32 = 0x11172beb;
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
 0x11172beb => {
  { let v: u32 = 0x1117bc98u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172c00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172c00); }
 let mut pc: u32 = 0x11172c00;
 loop { match pc {
 0x11172c00 => {
  { let v: u32 = 0xffffff6au32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172c0b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172c0b); }
 let mut pc: u32 = 0x11172c0b;
 loop { match pc {
 0x11172c0b => {
  { let v: u32 = 0xffffff76u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172c16(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172c16); }
 let mut pc: u32 = 0x11172c16;
 loop { match pc {
 0x11172c16 => {
  { let v: u32 = 0xffffff82u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172c1e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172c1e); }
 let mut pc: u32 = 0x11172c1e;
 loop { match pc {
 0x11172c1e => {
  { let v: u32 = 0xffffff4cu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1110a5e0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172c29(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172c29); }
 let mut pc: u32 = 0x11172c29;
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
 0x11172c29 => {
  { let v: u32 = 0x1117bcc0u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172c40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172c40); }
 let mut pc: u32 = 0x11172c40;
 loop { match pc {
 0x11172c40 => {
  { let v: u32 = 0xffffffeeu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172c48(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172c48); }
 let mut pc: u32 = 0x11172c48;
 loop { match pc {
 0x1105b1a0 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11185664u32); cpu.edx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.sub32(cpu.edx, cpu.ebx); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x1105b1ff; continue; }
  pc = 0x1105b1b7; continue;
 }
 0x1105b1b7 => {
  { cpu.sub32(cpu.r32(0x1acu32.wrapping_add(cpu.edx)), cpu.ebx); }
  if cpu.zf { pc = 0x1105b1ff; continue; }
  pc = 0x1105b1bf; continue;
 }
 0x1105b1bf => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x11u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x12u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = cpu.r16(0xeu32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1105b249; continue; }
  pc = 0x1105b1d2; continue;
 }
 0x1105b1d2 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = 0x78u32.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x1105b245; continue; }
  pc = 0x1105b1f7; continue;
 }
 0x1105b1f7 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x1105b239; continue; }
  pc = 0x1105b1fd; continue;
 }
 0x1105b1fd => {
  pc = 0x1105b232; continue;
 }
 0x1105b1ff => {
  { let v: u16 = cpu.r16(0xeu32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1105b249; continue; }
  pc = 0x1105b208; continue;
 }
 0x1105b208 => {
  { let v: u32 = cpu.edx.wrapping_add(0x78u32); cpu.edx = v; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1105b245; continue; }
  pc = 0x1105b210; continue;
 }
 0x1105b210 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x1105b245; continue; }
  pc = 0x1105b22c; continue;
 }
 0x1105b22c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x1105b239; continue; }
  pc = 0x1105b232; continue;
 }
 0x1105b232 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xc8u32.wrapping_add(cpu.esi), v); }
  pc = 0x1105b239; continue;
 }
 0x1105b239 => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.edx); cpu.ecx = v; }
  cpu.push(0x1105b245); f_11003d70(cpu);
  pc = 0x1105b245; continue;
 }
 0x1105b245 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xeu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1105b249; continue;
 }
 0x1105b249 => {
  { let v: u16 = cpu.r16(0xeu32.wrapping_add(cpu.ebp)); cpu.edi = (cpu.edi & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.edi as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1105b2fe; continue; }
  pc = 0x1105b256; continue;
 }
 0x1105b256 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v: u32 = cpu.edi & 0xffffu32; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = 0x78u32.wrapping_add(cpu.ecx); cpu.esi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edi.wrapping_mul(2)); cpu.edx = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x1105b2fa; continue; }
  pc = 0x1105b27b; continue;
 }
 0x1105b27b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x1105b288; continue; }
  pc = 0x1105b281; continue;
 }
 0x1105b281 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xc8u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1105b288; continue;
 }
 0x1105b288 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.esi)), cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1105b2e8; continue; }
  pc = 0x1105b292; continue;
 }
 0x1105b292 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x10u32); cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  if cpu.zf { pc = 0x1105b2d4; continue; }
  pc = 0x1105b29f; continue;
 }
 0x1105b29f => {
  { let v: u32 = cpu.r32(0x11175030u32); cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.ebp; cpu.push(0x1105b2a8); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x1117505cu32); cpu.push(0x1105b2af); cpu.call(t);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 1u32); cpu.ecx = v; }
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.ebp; cpu.push(0x1105b2bd); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175060u32); cpu.push(0x1105b2c4); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175058u32); cpu.push(0x1105b2cb); cpu.call(t);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x1105b2e8; continue;
 }
 0x1105b2d4 => {
  { let v: u32 = cpu.add32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x111750b0u32); cpu.push(0x1105b2de); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175058u32); cpu.push(0x1105b2e5); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x1105b2e8; continue;
 }
 0x1105b2e8 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u16 = (cpu.edi as u16); cpu.w16(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(2)), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esi), v); }
  pc = 0x1105b2fa; continue;
 }
 0x1105b2fa => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xeu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1105b2fe; continue;
 }
 0x1105b2fe => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11172c48 => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x1105b1a0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172c50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172c50); }
 let mut pc: u32 = 0x11172c50;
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
 0x11172c50 => {
  { let v: u32 = 0x1117bd00u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172c60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172c60); }
 let mut pc: u32 = 0x11172c60;
 loop { match pc {
 0x11172c60 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_11114ce0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172c68(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172c68); }
 let mut pc: u32 = 0x11172c68;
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
 0x11172c68 => {
  { let v: u32 = 0x1117bd30u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172c80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172c80); }
 let mut pc: u32 = 0x11172c80;
 loop { match pc {
 0x11172c80 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11172c93); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172c97(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172c97); }
 let mut pc: u32 = 0x11172c97;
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
 0x11172c97 => {
  { let v: u32 = 0x1117bd58u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172cb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172cb0); }
 let mut pc: u32 = 0x11172cb0;
 loop { match pc {
 0x11172cb0 => {
  { let v: u32 = 0xffffffeeu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172cb8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172cb8); }
 let mut pc: u32 = 0x11172cb8;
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
 0x11172cb8 => {
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x1102bba0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172cc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172cc0); }
 let mut pc: u32 = 0x11172cc0;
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
 0x11172cc0 => {
  { let v: u32 = 0x1117bd80u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172cd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172cd0); }
 let mut pc: u32 = 0x11172cd0;
 loop { match pc {
 0x11172cd0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_11114ce0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172cd8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172cd8); }
 let mut pc: u32 = 0x11172cd8;
 loop { match pc {
 0x11172cd8 => {
  { cpu.sub32(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11172cf2; continue; }
  pc = 0x11172ce2; continue;
 }
 0x11172ce2 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0x38eu32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11172cf9; continue;
 }
 0x11172cf2 => {
  { let v: u32 = 0x0u32; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11172cf9; continue;
 }
 0x11172cf9 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101d430(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172d01(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172d01); }
 let mut pc: u32 = 0x11172d01;
 loop { match pc {
 0x11021ac0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edi)), cpu.ebp); }
  if cpu.zf { pc = 0x11021b53; continue; }
  pc = 0x11021ad1; continue;
 }
 0x11021ad1 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11175030u32); cpu.ebx = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11021b2c; continue; }
  pc = 0x11021ae3; continue;
 }
 0x11021ae3 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  pc = 0x11021aea; continue;
 }
 0x11021aea => {
  { let v: u32 = cpu.esi.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.edi))); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if cpu.zf { pc = 0x11021b0a; continue; }
  pc = 0x11021af2; continue;
 }
 0x11021af2 => {
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x11021af5); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x1117505cu32); cpu.push(0x11021afc); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x11021b01); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175054u32); cpu.push(0x11021b08); cpu.call(t);
  { let v: u32 = cpu.ebp; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x11021b0a; continue;
 }
 0x11021b0a => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0xcu32); cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  if (cpu.sf != cpu.of) { pc = 0x11021aea; continue; }
  pc = 0x11021b2b; continue;
 }
 0x11021b2b => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x11021b2c; continue;
 }
 0x11021b2c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x11021b31); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x1117505cu32); cpu.push(0x11021b38); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x11021b3d); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175054u32); cpu.push(0x11021b44); cpu.call(t);
  { let v: u32 = cpu.ebp; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x8u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11021b53 => {
  { let v: u32 = cpu.ebp; cpu.w32(0x8u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11172d01 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x3aau32); cpu.ecx = v; }
  pc = 0x11021ac0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172d0f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172d0f); }
 let mut pc: u32 = 0x11172d0f;
 loop { match pc {
 0x11172d0f => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x3b6u32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172d1d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172d1d); }
 let mut pc: u32 = 0x11172d1d;
 loop { match pc {
 0x11172d1d => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x3deu32); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172d2b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172d2b); }
 let mut pc: u32 = 0x11172d2b;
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
 0x11172d2b => {
  { let v: u32 = 0x1117bdb0u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172d40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172d40); }
 let mut pc: u32 = 0x11172d40;
 loop { match pc {
 0x11172d40 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffc0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11172d53); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172d57(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172d57); }
 let mut pc: u32 = 0x11172d57;
 loop { match pc {
 0x11172d57 => {
  { let v: u32 = cpu.r32(0xffffffc0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_11114ce0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172d5f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172d5f); }
 let mut pc: u32 = 0x11172d5f;
 loop { match pc {
 0x11172d5f => {
  { let v: u32 = cpu.r32(0xffffffc0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x38eu32); cpu.ecx = v; }
  f_1101d430(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172d6d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172d6d); }
 let mut pc: u32 = 0x11172d6d;
 loop { match pc {
 0x11021ac0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edi)), cpu.ebp); }
  if cpu.zf { pc = 0x11021b53; continue; }
  pc = 0x11021ad1; continue;
 }
 0x11021ad1 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11175030u32); cpu.ebx = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11021b2c; continue; }
  pc = 0x11021ae3; continue;
 }
 0x11021ae3 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  pc = 0x11021aea; continue;
 }
 0x11021aea => {
  { let v: u32 = cpu.esi.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.edi))); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if cpu.zf { pc = 0x11021b0a; continue; }
  pc = 0x11021af2; continue;
 }
 0x11021af2 => {
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x11021af5); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x1117505cu32); cpu.push(0x11021afc); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x11021b01); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175054u32); cpu.push(0x11021b08); cpu.call(t);
  { let v: u32 = cpu.ebp; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x11021b0a; continue;
 }
 0x11021b0a => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0xcu32); cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  if (cpu.sf != cpu.of) { pc = 0x11021aea; continue; }
  pc = 0x11021b2b; continue;
 }
 0x11021b2b => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x11021b2c; continue;
 }
 0x11021b2c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x11021b31); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x1117505cu32); cpu.push(0x11021b38); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x11021b3d); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175054u32); cpu.push(0x11021b44); cpu.call(t);
  { let v: u32 = cpu.ebp; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x8u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11021b53 => {
  { let v: u32 = cpu.ebp; cpu.w32(0x8u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11172d6d => {
  { let v: u32 = cpu.r32(0xffffffc0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x3aau32); cpu.ecx = v; }
  pc = 0x11021ac0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172d7b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172d7b); }
 let mut pc: u32 = 0x11172d7b;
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
 0x11172d7b => {
  { let v: u32 = 0x1117bdf8u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172d90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172d90); }
 let mut pc: u32 = 0x11172d90;
 loop { match pc {
 0x11172d90 => {
  { let v: u32 = 0xffffff30u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172d9b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172d9b); }
 let mut pc: u32 = 0x11172d9b;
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
 0x11172d9b => {
  { let v: u32 = 0x1117be38u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172db0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172db0); }
 let mut pc: u32 = 0x11172db0;
 loop { match pc {
 0x11172db0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffc0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11172dc3); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172dc7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172dc7); }
 let mut pc: u32 = 0x11172dc7;
 loop { match pc {
 0x11172dc7 => {
  { let v: u32 = cpu.r32(0xffffffc0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101dec0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172dcf(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172dcf); }
 let mut pc: u32 = 0x11172dcf;
 loop { match pc {
 0x11172dcf => {
  { let v: u32 = cpu.r32(0xffffffc0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x202u32); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172ddd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172ddd); }
 let mut pc: u32 = 0x11172ddd;
 loop { match pc {
 0x11172ddd => {
  { let v: u32 = cpu.r32(0xffffffc0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x204u32); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172deb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172deb); }
 let mut pc: u32 = 0x11172deb;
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
 0x11172deb => {
  { let v: u32 = 0x1117be60u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172e00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172e00); }
 let mut pc: u32 = 0x11172e00;
 loop { match pc {
 0x11172e00 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101dec0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172e08(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172e08); }
 let mut pc: u32 = 0x11172e08;
 loop { match pc {
 0x11172e08 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x202u32); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172e16(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172e16); }
 let mut pc: u32 = 0x11172e16;
 loop { match pc {
 0x11172e16 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x204u32); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172e24(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172e24); }
 let mut pc: u32 = 0x11172e24;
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
 0x11172e24 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x236u32); cpu.ecx = v; }
  pc = 0x1101d530; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172e32(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172e32); }
 let mut pc: u32 = 0x11172e32;
 loop { match pc {
 0x1101e110 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u16 = cpu.r16(0x10u32.wrapping_add(cpu.ebx)); cpu.edi = (cpu.edi & 0xffff0000) | v as u32; }
  { cpu.and16((cpu.edi as u16), (cpu.edi as u16)); }
  if cpu.zf { pc = 0x1101e1de; continue; }
  pc = 0x1101e126; continue;
 }
 0x1101e126 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.edi & 0xffffu32; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = 0x78u32.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edi.wrapping_mul(2)); cpu.ecx = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(2))), 0x0u16); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x1101e1d7; continue; }
  pc = 0x1101e150; continue;
 }
 0x1101e150 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x1101e15f; continue; }
  pc = 0x1101e156; continue;
 }
 0x1101e156 => {
  { let v: u16 = 0x0u16; cpu.w16(0xc8u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1101e15f; continue;
 }
 0x1101e15f => {
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.esi)), cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1101e1c5; continue; }
  pc = 0x1101e16d; continue;
 }
 0x1101e16d => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x10u32); cpu.eax = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  if cpu.zf { pc = 0x1101e1af; continue; }
  pc = 0x1101e17a; continue;
 }
 0x1101e17a => {
  { let v: u32 = cpu.r32(0x11175030u32); cpu.ebx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x1101e183); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x1117505cu32); cpu.push(0x1101e18a); cpu.call(t);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 1u32); cpu.eax = v; }
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x1101e198); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175060u32); cpu.push(0x1101e19f); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175058u32); cpu.push(0x1101e1a6); cpu.call(t);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x1101e1c5; continue;
 }
 0x1101e1af => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  let t = cpu.r32(0x111750b0u32); cpu.push(0x1101e1bb); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175058u32); cpu.push(0x1101e1c2); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x1101e1c5; continue;
 }
 0x1101e1c5 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u16 = (cpu.edi as u16); cpu.w16(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esi), v); }
  pc = 0x1101e1d7; continue;
 }
 0x1101e1d7 => {
  { let v: u16 = 0x0u16; cpu.w16(0x10u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x1101e1de; continue;
 }
 0x1101e1de => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11172e32 => {
  { cpu.sub32(cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11172e4a; continue; }
  pc = 0x11172e3c; continue;
 }
 0x11172e3c => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffb4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11172e51; continue;
 }
 0x11172e4a => {
  { let v: u32 = 0x0u32; cpu.w32(0xffffffb4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11172e51; continue;
 }
 0x11172e51 => {
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  pc = 0x1101e110; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172e59(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172e59); }
 let mut pc: u32 = 0x11172e59;
 loop { match pc {
 0x11172e59 => {
  { cpu.sub32(cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11172e71; continue; }
  pc = 0x11172e63; continue;
 }
 0x11172e63 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0x16u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11172e78; continue;
 }
 0x11172e71 => {
  { let v: u32 = 0x0u32; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11172e78; continue;
 }
 0x11172e78 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101d7c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172e80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172e80); }
 let mut pc: u32 = 0x11172e80;
 loop { match pc {
 0x11172e80 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x1e8u32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172e8e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172e8e); }
 let mut pc: u32 = 0x11172e8e;
 loop { match pc {
 0x11172e8e => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172e96(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172e96); }
 let mut pc: u32 = 0x11172e96;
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
 0x11172e96 => {
  { let v: u32 = 0x1117bea0u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172ea0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172ea0); }
 let mut pc: u32 = 0x11172ea0;
 loop { match pc {
 0x11172ea0 => {
  { let v: u32 = 0xffffffd8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d430(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172ea8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172ea8); }
 let mut pc: u32 = 0x11172ea8;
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
 0x11172ea8 => {
  { let v: u32 = 0x1117bf00u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172ec0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172ec0); }
 let mut pc: u32 = 0x11172ec0;
 loop { match pc {
 0x11172ec0 => {
  { let v: u32 = 0xffffffeeu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172ec8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172ec8); }
 let mut pc: u32 = 0x11172ec8;
 loop { match pc {
 0x1105b1a0 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11185664u32); cpu.edx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.sub32(cpu.edx, cpu.ebx); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x1105b1ff; continue; }
  pc = 0x1105b1b7; continue;
 }
 0x1105b1b7 => {
  { cpu.sub32(cpu.r32(0x1acu32.wrapping_add(cpu.edx)), cpu.ebx); }
  if cpu.zf { pc = 0x1105b1ff; continue; }
  pc = 0x1105b1bf; continue;
 }
 0x1105b1bf => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x11u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x12u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = cpu.r16(0xeu32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1105b249; continue; }
  pc = 0x1105b1d2; continue;
 }
 0x1105b1d2 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = 0x78u32.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x1105b245; continue; }
  pc = 0x1105b1f7; continue;
 }
 0x1105b1f7 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x1105b239; continue; }
  pc = 0x1105b1fd; continue;
 }
 0x1105b1fd => {
  pc = 0x1105b232; continue;
 }
 0x1105b1ff => {
  { let v: u16 = cpu.r16(0xeu32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1105b249; continue; }
  pc = 0x1105b208; continue;
 }
 0x1105b208 => {
  { let v: u32 = cpu.edx.wrapping_add(0x78u32); cpu.edx = v; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1105b245; continue; }
  pc = 0x1105b210; continue;
 }
 0x1105b210 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x1105b245; continue; }
  pc = 0x1105b22c; continue;
 }
 0x1105b22c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x1105b239; continue; }
  pc = 0x1105b232; continue;
 }
 0x1105b232 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xc8u32.wrapping_add(cpu.esi), v); }
  pc = 0x1105b239; continue;
 }
 0x1105b239 => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.edx); cpu.ecx = v; }
  cpu.push(0x1105b245); f_11003d70(cpu);
  pc = 0x1105b245; continue;
 }
 0x1105b245 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xeu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1105b249; continue;
 }
 0x1105b249 => {
  { let v: u16 = cpu.r16(0xeu32.wrapping_add(cpu.ebp)); cpu.edi = (cpu.edi & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.edi as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1105b2fe; continue; }
  pc = 0x1105b256; continue;
 }
 0x1105b256 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v: u32 = cpu.edi & 0xffffu32; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = 0x78u32.wrapping_add(cpu.ecx); cpu.esi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edi.wrapping_mul(2)); cpu.edx = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x1105b2fa; continue; }
  pc = 0x1105b27b; continue;
 }
 0x1105b27b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x1105b288; continue; }
  pc = 0x1105b281; continue;
 }
 0x1105b281 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xc8u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1105b288; continue;
 }
 0x1105b288 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.esi)), cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1105b2e8; continue; }
  pc = 0x1105b292; continue;
 }
 0x1105b292 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x10u32); cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  if cpu.zf { pc = 0x1105b2d4; continue; }
  pc = 0x1105b29f; continue;
 }
 0x1105b29f => {
  { let v: u32 = cpu.r32(0x11175030u32); cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.ebp; cpu.push(0x1105b2a8); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x1117505cu32); cpu.push(0x1105b2af); cpu.call(t);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 1u32); cpu.ecx = v; }
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.ebp; cpu.push(0x1105b2bd); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175060u32); cpu.push(0x1105b2c4); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175058u32); cpu.push(0x1105b2cb); cpu.call(t);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x1105b2e8; continue;
 }
 0x1105b2d4 => {
  { let v: u32 = cpu.add32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x111750b0u32); cpu.push(0x1105b2de); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175058u32); cpu.push(0x1105b2e5); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x1105b2e8; continue;
 }
 0x1105b2e8 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u16 = (cpu.edi as u16); cpu.w16(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(2)), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esi), v); }
  pc = 0x1105b2fa; continue;
 }
 0x1105b2fa => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xeu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1105b2fe; continue;
 }
 0x1105b2fe => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11172ec8 => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x1105b1a0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172ed0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172ed0); }
 let mut pc: u32 = 0x11172ed0;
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
 0x11172ed0 => {
  { let v: u32 = 0x1117bf28u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172ee0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172ee0); }
 let mut pc: u32 = 0x11172ee0;
 loop { match pc {
 0x11172ee0 => {
  { let v: u32 = 0xffffffd8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11012240(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172ee8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172ee8); }
 let mut pc: u32 = 0x11172ee8;
 loop { match pc {
 0x11172ee8 => {
  { let v: u32 = 0xffffffeeu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172ef0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172ef0); }
 let mut pc: u32 = 0x11172ef0;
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
 0x11172ef0 => {
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x1102bba0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172ef8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172ef8); }
 let mut pc: u32 = 0x11172ef8;
 loop { match pc {
 0x11172ef8 => {
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x4u32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172f03(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172f03); }
 let mut pc: u32 = 0x11172f03;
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
 0x11172f03 => {
  { let v: u32 = 0x1117bf58u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172f10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172f10); }
 let mut pc: u32 = 0x11172f10;
 loop { match pc {
 0x11172f10 => {
  { let v: u32 = 0xffffffb4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d430(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172f18(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172f18); }
 let mut pc: u32 = 0x11172f18;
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
 0x11172f18 => {
  { let v: u32 = 0x1117bf98u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172f30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172f30); }
 let mut pc: u32 = 0x11172f30;
 loop { match pc {
 0x11172f30 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_11114ce0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172f38(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172f38); }
 let mut pc: u32 = 0x11172f38;
 loop { match pc {
 0x11172f38 => {
  { cpu.sub32(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11172f52; continue; }
  pc = 0x11172f42; continue;
 }
 0x11172f42 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0x38eu32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11172f59; continue;
 }
 0x11172f52 => {
  { let v: u32 = 0x0u32; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11172f59; continue;
 }
 0x11172f59 => {
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101d430(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172f61(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172f61); }
 let mut pc: u32 = 0x11172f61;
 loop { match pc {
 0x11172f61 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x3a2u32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172f6f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172f6f); }
 let mut pc: u32 = 0x11172f6f;
 loop { match pc {
 0x11172f6f => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x3aeu32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172f7d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172f7d); }
 let mut pc: u32 = 0x11172f7d;
 loop { match pc {
 0x1101dce0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x1101dd18; continue; }
  pc = 0x1101dced; continue;
 }
 0x1101dced => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11175030u32); cpu.edi = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x1101dcf7); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x1117505cu32); cpu.push(0x1101dcfe); cpu.call(t);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x1101dd04); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175054u32); cpu.push(0x1101dd0b); cpu.call(t);
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x14u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1101dd18 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x14u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11172f7d => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x3deu32); cpu.ecx = v; }
  pc = 0x1101dce0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172f8b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172f8b); }
 let mut pc: u32 = 0x11172f8b;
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
 0x11172f8b => {
  { let v: u32 = 0x1117bfc0u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172fa0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172fa0); }
 let mut pc: u32 = 0x11172fa0;
 loop { match pc {
 0x11172fa0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11172fb3); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172fb7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172fb7); }
 let mut pc: u32 = 0x11172fb7;
 loop { match pc {
 0x11172fb7 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_11114ce0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172fbf(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172fbf); }
 let mut pc: u32 = 0x11172fbf;
 loop { match pc {
 0x11172fbf => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x38eu32); cpu.ecx = v; }
  f_1101d430(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172fcd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172fcd); }
 let mut pc: u32 = 0x11172fcd;
 loop { match pc {
 0x11172fcd => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x3a2u32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172fdb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172fdb); }
 let mut pc: u32 = 0x11172fdb;
 loop { match pc {
 0x11172fdb => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x3aeu32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172fe9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172fe9); }
 let mut pc: u32 = 0x11172fe9;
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
 0x11172fe9 => {
  { let v: u32 = 0x1117c008u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173000(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173000); }
 let mut pc: u32 = 0x11173000;
 loop { match pc {
 0x11173000 => {
  { let v: u32 = 0xfffffe7cu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11012240(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117300b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117300b); }
 let mut pc: u32 = 0x1117300b;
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
 0x1117300b => {
  { let v: u32 = 0x1117c050u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173020(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173020); }
 let mut pc: u32 = 0x11173020;
 loop { match pc {
 0x11173020 => {
  { let v: u32 = 0xffffffeeu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173028(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173028); }
 let mut pc: u32 = 0x11173028;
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
 0x11173028 => {
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x1102bba0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173030(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173030); }
 let mut pc: u32 = 0x11173030;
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
 0x11173030 => {
  { let v: u32 = 0x1117c078u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173040(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173040); }
 let mut pc: u32 = 0x11173040;
 loop { match pc {
 0x11173040 => {
  { let v: u32 = 0xfffffefcu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11012240(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117304b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117304b); }
 let mut pc: u32 = 0x1117304b;
 loop { match pc {
 0x1117304b => {
  { let v: u32 = 0xffffff3eu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173056(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173056); }
 let mut pc: u32 = 0x11173056;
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
 0x11173056 => {
  { let v: u32 = 0xffffff34u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x1102bba0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173061(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173061); }
 let mut pc: u32 = 0x11173061;
 loop { match pc {
 0x11173061 => {
  { let v: u32 = 0xffffff1au32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117306c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117306c); }
 let mut pc: u32 = 0x1117306c;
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
 0x1117306c => {
  { let v: u32 = 0xffffff10u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x1102bba0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173077(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173077); }
 let mut pc: u32 = 0x11173077;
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
 0x11173077 => {
  { let v: u32 = 0x1117c0a8u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173090(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173090); }
 let mut pc: u32 = 0x11173090;
 loop { match pc {
 0x11173090 => {
  { let v: u32 = 0xffffffb4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11012240(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173098(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173098); }
 let mut pc: u32 = 0x11173098;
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
 0x11173098 => {
  { let v: u32 = 0x1117c0f0u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111730b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111730b0); }
 let mut pc: u32 = 0x111730b0;
 loop { match pc {
 0x111730b0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x111730c3); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111730c7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111730c7); }
 let mut pc: u32 = 0x111730c7;
 loop { match pc {
 0x111730c7 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_11114ce0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111730cf(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111730cf); }
 let mut pc: u32 = 0x111730cf;
 loop { match pc {
 0x111730cf => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x38eu32); cpu.ecx = v; }
  f_1101d430(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111730dd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111730dd); }
 let mut pc: u32 = 0x111730dd;
 loop { match pc {
 0x1101dce0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x1101dd18; continue; }
  pc = 0x1101dced; continue;
 }
 0x1101dced => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11175030u32); cpu.edi = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x1101dcf7); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x1117505cu32); cpu.push(0x1101dcfe); cpu.call(t);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x1101dd04); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175054u32); cpu.push(0x1101dd0b); cpu.call(t);
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x14u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1101dd18 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x14u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x111730dd => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x396u32); cpu.ecx = v; }
  pc = 0x1101dce0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111730eb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111730eb); }
 let mut pc: u32 = 0x111730eb;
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
 0x111730eb => {
  { let v: u32 = 0x1117c118u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173100(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173100); }
 let mut pc: u32 = 0x11173100;
 loop { match pc {
 0x11173100 => {
  { let v: u32 = 0xffffffccu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d430(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173108(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173108); }
 let mut pc: u32 = 0x11173108;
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
 0x11173108 => {
  { let v: u32 = 0x1117c158u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173120(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173120); }
 let mut pc: u32 = 0x11173120;
 loop { match pc {
 0x11173120 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x20u32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117312b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117312b); }
 let mut pc: u32 = 0x1117312b;
 loop { match pc {
 0x1117312b => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x2cu32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173136(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173136); }
 let mut pc: u32 = 0x11173136;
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
 0x11173136 => {
  { let v: u32 = 0x1117c180u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173140(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173140); }
 let mut pc: u32 = 0x11173140;
 loop { match pc {
 0x11173140 => {
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173148(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173148); }
 let mut pc: u32 = 0x11173148;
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
 0x11173148 => {
  { let v: u32 = 0x1117c1b0u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173160(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173160); }
 let mut pc: u32 = 0x11173160;
 loop { match pc {
 0x11173160 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_11114ce0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173168(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173168); }
 let mut pc: u32 = 0x11173168;
 loop { match pc {
 0x11173168 => {
  { cpu.sub32(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11173182; continue; }
  pc = 0x11173172; continue;
 }
 0x11173172 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0x38eu32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x11173189; continue;
 }
 0x11173182 => {
  { let v: u32 = 0x0u32; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x11173189; continue;
 }
 0x11173189 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101d430(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173191(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173191); }
 let mut pc: u32 = 0x11173191;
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
 0x11173191 => {
  { let v: u32 = 0x1117c1d8u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111731a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111731a0); }
 let mut pc: u32 = 0x111731a0;
 loop { match pc {
 0x111731a0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x111731b3); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111731b7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111731b7); }
 let mut pc: u32 = 0x111731b7;
 loop { match pc {
 0x111731b7 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_11114ce0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111731bf(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111731bf); }
 let mut pc: u32 = 0x111731bf;
 loop { match pc {
 0x111731bf => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x38eu32); cpu.ecx = v; }
  f_1101d430(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111731cd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111731cd); }
 let mut pc: u32 = 0x111731cd;
 loop { match pc {
 0x111731cd => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x38eu32); cpu.ecx = v; }
  f_11091730(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111731db(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111731db); }
 let mut pc: u32 = 0x111731db;
 loop { match pc {
 0x1101dce0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x1101dd18; continue; }
  pc = 0x1101dced; continue;
 }
 0x1101dced => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11175030u32); cpu.edi = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x1101dcf7); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x1117505cu32); cpu.push(0x1101dcfe); cpu.call(t);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x1101dd04); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175054u32); cpu.push(0x1101dd0b); cpu.call(t);
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x14u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1101dd18 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x14u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x111731db => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x3dcu32); cpu.ecx = v; }
  pc = 0x1101dce0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111731e9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111731e9); }
 let mut pc: u32 = 0x111731e9;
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
 0x111731e9 => {
  { let v: u32 = 0x1117c208u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173200(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173200); }
 let mut pc: u32 = 0x11173200;
 loop { match pc {
 0x11173200 => {
  { let v: u32 = 0xffffffa2u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173208(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173208); }
 let mut pc: u32 = 0x11173208;
 loop { match pc {
 0x11173208 => {
  { let v: u32 = 0xffffffa0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173210(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173210); }
 let mut pc: u32 = 0x11173210;
 loop { match pc {
 0x11173210 => {
  { let v: u32 = 0xffffffb6u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173218(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173218); }
 let mut pc: u32 = 0x11173218;
 loop { match pc {
 0x11173218 => {
  { let v: u32 = 0xffffffbcu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173220(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173220); }
 let mut pc: u32 = 0x11173220;
 loop { match pc {
 0x11173220 => {
  { let v: u32 = 0xffffffa0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1109c150(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173228(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173228); }
 let mut pc: u32 = 0x11173228;
 loop { match pc {
 0x11173228 => {
  { let v: u32 = 0xffffffa0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173230(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173230); }
 let mut pc: u32 = 0x11173230;
 loop { match pc {
 0x11173230 => {
  { let v: u32 = 0xffffffb6u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173238(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173238); }
 let mut pc: u32 = 0x11173238;
 loop { match pc {
 0x11173238 => {
  { let v: u32 = cpu.r32(0xffffff90u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173240(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173240); }
 let mut pc: u32 = 0x11173240;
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
 0x11173240 => {
  { let v: u32 = 0x1117c250u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173250(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173250); }
 let mut pc: u32 = 0x11173250;
 loop { match pc {
 0x11173250 => {
  { let v: u32 = 0xffffff60u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117325b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117325b); }
 let mut pc: u32 = 0x1117325b;
 loop { match pc {
 0x1117325b => {
  { let v: u32 = 0xffffff68u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173266(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173266); }
 let mut pc: u32 = 0x11173266;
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
 0x11173266 => {
  { let v: u32 = 0xffffff60u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x110a03a0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173271(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173271); }
 let mut pc: u32 = 0x11173271;
 loop { match pc {
 0x11173271 => {
  { let v: u32 = 0xffffff60u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117327c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117327c); }
 let mut pc: u32 = 0x1117327c;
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
 0x1117327c => {
  { let v: u32 = 0x1117c2b0u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173290(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173290); }
 let mut pc: u32 = 0x11173290;
 loop { match pc {
 0x11173290 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_110f0cb0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173298(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173298); }
 let mut pc: u32 = 0x11173298;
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
 0x11173298 => {
  { let v: u32 = 0x1117c2f0u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111732b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111732b0); }
 let mut pc: u32 = 0x111732b0;
 loop { match pc {
 0x111732b0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x111732c3); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111732c7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111732c7); }
 let mut pc: u32 = 0x111732c7;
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
 0x111732c7 => {
  { let v: u32 = 0x1117c318u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111732e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111732e0); }
 let mut pc: u32 = 0x111732e0;
 loop { match pc {
 0x1101e110 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u16 = cpu.r16(0x10u32.wrapping_add(cpu.ebx)); cpu.edi = (cpu.edi & 0xffff0000) | v as u32; }
  { cpu.and16((cpu.edi as u16), (cpu.edi as u16)); }
  if cpu.zf { pc = 0x1101e1de; continue; }
  pc = 0x1101e126; continue;
 }
 0x1101e126 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.edi & 0xffffu32; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = 0x78u32.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edi.wrapping_mul(2)); cpu.ecx = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(2))), 0x0u16); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x1101e1d7; continue; }
  pc = 0x1101e150; continue;
 }
 0x1101e150 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x1101e15f; continue; }
  pc = 0x1101e156; continue;
 }
 0x1101e156 => {
  { let v: u16 = 0x0u16; cpu.w16(0xc8u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1101e15f; continue;
 }
 0x1101e15f => {
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.esi)), cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1101e1c5; continue; }
  pc = 0x1101e16d; continue;
 }
 0x1101e16d => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x10u32); cpu.eax = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  if cpu.zf { pc = 0x1101e1af; continue; }
  pc = 0x1101e17a; continue;
 }
 0x1101e17a => {
  { let v: u32 = cpu.r32(0x11175030u32); cpu.ebx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x1101e183); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x1117505cu32); cpu.push(0x1101e18a); cpu.call(t);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 1u32); cpu.eax = v; }
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x1101e198); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175060u32); cpu.push(0x1101e19f); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175058u32); cpu.push(0x1101e1a6); cpu.call(t);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x1101e1c5; continue;
 }
 0x1101e1af => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  let t = cpu.r32(0x111750b0u32); cpu.push(0x1101e1bb); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175058u32); cpu.push(0x1101e1c2); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x1101e1c5; continue;
 }
 0x1101e1c5 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u16 = (cpu.edi as u16); cpu.w16(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esi), v); }
  pc = 0x1101e1d7; continue;
 }
 0x1101e1d7 => {
  { let v: u16 = 0x0u16; cpu.w16(0x10u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x1101e1de; continue;
 }
 0x1101e1de => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x111732e0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  pc = 0x1101e110; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111732eb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111732eb); }
 let mut pc: u32 = 0x111732eb;
 loop { match pc {
 0x111732eb => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x16u32); cpu.ecx = v; }
  f_1101d7c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111732f6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111732f6); }
 let mut pc: u32 = 0x111732f6;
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
 0x111732f6 => {
  { let v: u32 = 0x1117c340u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173300(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173300); }
 let mut pc: u32 = 0x11173300;
 loop { match pc {
 0x11173300 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_11114ce0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173308(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173308); }
 let mut pc: u32 = 0x11173308;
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
 0x11173308 => {
  { let v: u32 = 0x1117c370u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173320(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173320); }
 let mut pc: u32 = 0x11173320;
 loop { match pc {
 0x11173320 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11173333); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173337(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173337); }
 let mut pc: u32 = 0x11173337;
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
 0x11173337 => {
  { let v: u32 = 0x1117c398u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173350(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173350); }
 let mut pc: u32 = 0x11173350;
 loop { match pc {
 0x11173350 => {
  { let v: u32 = 0xffffffacu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1109c150(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173358(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173358); }
 let mut pc: u32 = 0x11173358;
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
 0x11173358 => {
  { let v: u32 = 0x1117c3c0u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173370(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173370); }
 let mut pc: u32 = 0x11173370;
 loop { match pc {
 0x11173370 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_110f0cb0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173378(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173378); }
 let mut pc: u32 = 0x11173378;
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
 0x11173378 => {
  { let v: u32 = 0x1117c3e8u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173390(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173390); }
 let mut pc: u32 = 0x11173390;
 loop { match pc {
 0x11173390 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x111733a3); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111733a7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111733a7); }
 let mut pc: u32 = 0x111733a7;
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
 0x111733a7 => {
  { let v: u32 = 0x1117c410u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111733c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111733c0); }
 let mut pc: u32 = 0x111733c0;
 loop { match pc {
 0x111733c0 => {
  { let v: u32 = 0xfffffea0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11012240(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111733cb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111733cb); }
 let mut pc: u32 = 0x111733cb;
 loop { match pc {
 0x111733cb => {
  { let v: u32 = 0xffffff6au32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111733d6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111733d6); }
 let mut pc: u32 = 0x111733d6;
 loop { match pc {
 0x111733d6 => {
  { let v: u32 = 0xffffff76u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111733e1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111733e1); }
 let mut pc: u32 = 0x111733e1;
 loop { match pc {
 0x111733e1 => {
  { let v: u32 = 0xffffff82u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111733e9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111733e9); }
 let mut pc: u32 = 0x111733e9;
 loop { match pc {
 0x111733e9 => {
  { let v: u32 = 0xffffff4cu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1110a5e0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111733f4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111733f4); }
 let mut pc: u32 = 0x111733f4;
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
 0x111733f4 => {
  { let v: u32 = 0x1117c438u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173400(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173400); }
 let mut pc: u32 = 0x11173400;
 loop { match pc {
 0x11173400 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_11114ce0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173408(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173408); }
 let mut pc: u32 = 0x11173408;
 loop { match pc {
 0x11173408 => {
  { cpu.sub32(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11173422; continue; }
  pc = 0x11173412; continue;
 }
 0x11173412 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0x38eu32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x11173429; continue;
 }
 0x11173422 => {
  { let v: u32 = 0x0u32; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x11173429; continue;
 }
 0x11173429 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101d430(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173431(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173431); }
 let mut pc: u32 = 0x11173431;
 loop { match pc {
 0x1101dce0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x1101dd18; continue; }
  pc = 0x1101dced; continue;
 }
 0x1101dced => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11175030u32); cpu.edi = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x1101dcf7); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x1117505cu32); cpu.push(0x1101dcfe); cpu.call(t);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x1101dd04); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175054u32); cpu.push(0x1101dd0b); cpu.call(t);
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x14u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1101dd18 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x14u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11173431 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x392u32); cpu.ecx = v; }
  pc = 0x1101dce0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117343f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117343f); }
 let mut pc: u32 = 0x1117343f;
 loop { match pc {
 0x1117343f => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x3b6u32); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117344d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117344d); }
 let mut pc: u32 = 0x1117344d;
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
 0x1117344d => {
  { let v: u32 = 0x1117c480u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173460(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173460); }
 let mut pc: u32 = 0x11173460;
 loop { match pc {
 0x11173460 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11173473); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173477(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173477); }
 let mut pc: u32 = 0x11173477;
 loop { match pc {
 0x11173477 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101dec0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117347f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117347f); }
 let mut pc: u32 = 0x1117347f;
 loop { match pc {
 0x1117347f => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x1eeu32); cpu.ecx = v; }
  f_1110a5e0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117348d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117348d); }
 let mut pc: u32 = 0x1117348d;
 loop { match pc {
 0x1117348d => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x32cu32); cpu.ecx = v; }
  f_11012240(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117349b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117349b); }
 let mut pc: u32 = 0x1117349b;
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
 0x1117349b => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x338u32); cpu.ecx = v; }
  pc = 0x1101d530; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111734a9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111734a9); }
 let mut pc: u32 = 0x111734a9;
 loop { match pc {
 0x111734a9 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_11114ce0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111734b1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111734b1); }
 let mut pc: u32 = 0x111734b1;
 loop { match pc {
 0x111734b1 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x38eu32); cpu.ecx = v; }
  f_1101d430(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111734bf(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111734bf); }
 let mut pc: u32 = 0x111734bf;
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
 0x111734bf => {
  { let v: u32 = 0x1117c4c0u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111734d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111734d0); }
 let mut pc: u32 = 0x111734d0;
 loop { match pc {
 0x111734d0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101dec0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111734d8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111734d8); }
 let mut pc: u32 = 0x111734d8;
 loop { match pc {
 0x111734d8 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x1eeu32); cpu.ecx = v; }
  f_1110a5e0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111734e6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111734e6); }
 let mut pc: u32 = 0x111734e6;
 loop { match pc {
 0x111734e6 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x32cu32); cpu.ecx = v; }
  f_11012240(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111734f4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111734f4); }
 let mut pc: u32 = 0x111734f4;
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
 0x111734f4 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x338u32); cpu.ecx = v; }
  pc = 0x1101d530; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173502(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173502); }
 let mut pc: u32 = 0x11173502;
 loop { match pc {
 0x11173502 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x354u32); cpu.ecx = v; }
  f_11103cc0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173510(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173510); }
 let mut pc: u32 = 0x11173510;
 loop { match pc {
 0x11173510 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x38cu32); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117351e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117351e); }
 let mut pc: u32 = 0x1117351e;
 loop { match pc {
 0x1101e110 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u16 = cpu.r16(0x10u32.wrapping_add(cpu.ebx)); cpu.edi = (cpu.edi & 0xffff0000) | v as u32; }
  { cpu.and16((cpu.edi as u16), (cpu.edi as u16)); }
  if cpu.zf { pc = 0x1101e1de; continue; }
  pc = 0x1101e126; continue;
 }
 0x1101e126 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.edi & 0xffffu32; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = 0x78u32.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edi.wrapping_mul(2)); cpu.ecx = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(2))), 0x0u16); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x1101e1d7; continue; }
  pc = 0x1101e150; continue;
 }
 0x1101e150 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x1101e15f; continue; }
  pc = 0x1101e156; continue;
 }
 0x1101e156 => {
  { let v: u16 = 0x0u16; cpu.w16(0xc8u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1101e15f; continue;
 }
 0x1101e15f => {
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.esi)), cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1101e1c5; continue; }
  pc = 0x1101e16d; continue;
 }
 0x1101e16d => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x10u32); cpu.eax = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  if cpu.zf { pc = 0x1101e1af; continue; }
  pc = 0x1101e17a; continue;
 }
 0x1101e17a => {
  { let v: u32 = cpu.r32(0x11175030u32); cpu.ebx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x1101e183); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x1117505cu32); cpu.push(0x1101e18a); cpu.call(t);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 1u32); cpu.eax = v; }
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x1101e198); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175060u32); cpu.push(0x1101e19f); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175058u32); cpu.push(0x1101e1a6); cpu.call(t);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x1101e1c5; continue;
 }
 0x1101e1af => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  let t = cpu.r32(0x111750b0u32); cpu.push(0x1101e1bb); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175058u32); cpu.push(0x1101e1c2); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x1101e1c5; continue;
 }
 0x1101e1c5 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u16 = (cpu.edi as u16); cpu.w16(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esi), v); }
  pc = 0x1101e1d7; continue;
 }
 0x1101e1d7 => {
  { let v: u16 = 0x0u16; cpu.w16(0x10u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x1101e1de; continue;
 }
 0x1101e1de => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1117351e => {
  { cpu.sub32(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11173536; continue; }
  pc = 0x11173528; continue;
 }
 0x11173528 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffb8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1117353d; continue;
 }
 0x11173536 => {
  { let v: u32 = 0x0u32; cpu.w32(0xffffffb8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1117353d; continue;
 }
 0x1117353d => {
  { let v: u32 = cpu.r32(0xffffffb8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  pc = 0x1101e110; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173545(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173545); }
 let mut pc: u32 = 0x11173545;
 loop { match pc {
 0x11173545 => {
  { cpu.sub32(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x1117355d; continue; }
  pc = 0x1117354f; continue;
 }
 0x1117354f => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0x16u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x11173564; continue;
 }
 0x1117355d => {
  { let v: u32 = 0x0u32; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x11173564; continue;
 }
 0x11173564 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101d7c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117356c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117356c); }
 let mut pc: u32 = 0x1117356c;
 loop { match pc {
 0x1117356c => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x1e8u32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117357a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117357a); }
 let mut pc: u32 = 0x1117357a;
 loop { match pc {
 0x1117357a => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173582(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173582); }
 let mut pc: u32 = 0x11173582;
 loop { match pc {
 0x11173582 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_11021970(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117358a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117358a); }
 let mut pc: u32 = 0x1117358a;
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
 0x1117358a => {
  { let v: u32 = 0x1117c518u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111735a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111735a0); }
 let mut pc: u32 = 0x111735a0;
 loop { match pc {
 0x111735a0 => {
  { let v: u32 = 0xffffffeeu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111735a8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111735a8); }
 let mut pc: u32 = 0x111735a8;
 loop { match pc {
 0x1105b1a0 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11185664u32); cpu.edx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.sub32(cpu.edx, cpu.ebx); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x1105b1ff; continue; }
  pc = 0x1105b1b7; continue;
 }
 0x1105b1b7 => {
  { cpu.sub32(cpu.r32(0x1acu32.wrapping_add(cpu.edx)), cpu.ebx); }
  if cpu.zf { pc = 0x1105b1ff; continue; }
  pc = 0x1105b1bf; continue;
 }
 0x1105b1bf => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x11u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x12u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = cpu.r16(0xeu32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1105b249; continue; }
  pc = 0x1105b1d2; continue;
 }
 0x1105b1d2 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = 0x78u32.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x1105b245; continue; }
  pc = 0x1105b1f7; continue;
 }
 0x1105b1f7 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x1105b239; continue; }
  pc = 0x1105b1fd; continue;
 }
 0x1105b1fd => {
  pc = 0x1105b232; continue;
 }
 0x1105b1ff => {
  { let v: u16 = cpu.r16(0xeu32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1105b249; continue; }
  pc = 0x1105b208; continue;
 }
 0x1105b208 => {
  { let v: u32 = cpu.edx.wrapping_add(0x78u32); cpu.edx = v; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1105b245; continue; }
  pc = 0x1105b210; continue;
 }
 0x1105b210 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x1105b245; continue; }
  pc = 0x1105b22c; continue;
 }
 0x1105b22c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x1105b239; continue; }
  pc = 0x1105b232; continue;
 }
 0x1105b232 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xc8u32.wrapping_add(cpu.esi), v); }
  pc = 0x1105b239; continue;
 }
 0x1105b239 => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.edx); cpu.ecx = v; }
  cpu.push(0x1105b245); f_11003d70(cpu);
  pc = 0x1105b245; continue;
 }
 0x1105b245 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xeu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1105b249; continue;
 }
 0x1105b249 => {
  { let v: u16 = cpu.r16(0xeu32.wrapping_add(cpu.ebp)); cpu.edi = (cpu.edi & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.edi as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1105b2fe; continue; }
  pc = 0x1105b256; continue;
 }
 0x1105b256 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v: u32 = cpu.edi & 0xffffu32; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = 0x78u32.wrapping_add(cpu.ecx); cpu.esi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edi.wrapping_mul(2)); cpu.edx = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x1105b2fa; continue; }
  pc = 0x1105b27b; continue;
 }
 0x1105b27b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x1105b288; continue; }
  pc = 0x1105b281; continue;
 }
 0x1105b281 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xc8u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1105b288; continue;
 }
 0x1105b288 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.esi)), cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1105b2e8; continue; }
  pc = 0x1105b292; continue;
 }
 0x1105b292 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x10u32); cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  if cpu.zf { pc = 0x1105b2d4; continue; }
  pc = 0x1105b29f; continue;
 }
 0x1105b29f => {
  { let v: u32 = cpu.r32(0x11175030u32); cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.ebp; cpu.push(0x1105b2a8); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x1117505cu32); cpu.push(0x1105b2af); cpu.call(t);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 1u32); cpu.ecx = v; }
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.ebp; cpu.push(0x1105b2bd); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175060u32); cpu.push(0x1105b2c4); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175058u32); cpu.push(0x1105b2cb); cpu.call(t);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x1105b2e8; continue;
 }
 0x1105b2d4 => {
  { let v: u32 = cpu.add32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x111750b0u32); cpu.push(0x1105b2de); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175058u32); cpu.push(0x1105b2e5); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x1105b2e8; continue;
 }
 0x1105b2e8 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u16 = (cpu.edi as u16); cpu.w16(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(2)), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esi), v); }
  pc = 0x1105b2fa; continue;
 }
 0x1105b2fa => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xeu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1105b2fe; continue;
 }
 0x1105b2fe => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x111735a8 => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x1105b1a0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111735b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111735b0); }
 let mut pc: u32 = 0x111735b0;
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
 0x111735b0 => {
  { let v: u32 = 0x1117c590u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111735c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111735c0); }
 let mut pc: u32 = 0x111735c0;
 loop { match pc {
 0x111735c0 => {
  { let v: u32 = 0xffffffa0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11012240(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111735c8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111735c8); }
 let mut pc: u32 = 0x111735c8;
 loop { match pc {
 0x110e3d00 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11185664u32); cpu.edx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.sub32(cpu.edx, cpu.ebx); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110e3d5f; continue; }
  pc = 0x110e3d17; continue;
 }
 0x110e3d17 => {
  { cpu.sub32(cpu.r32(0x1acu32.wrapping_add(cpu.edx)), cpu.ebx); }
  if cpu.zf { pc = 0x110e3d5f; continue; }
  pc = 0x110e3d1f; continue;
 }
 0x110e3d1f => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0xdu32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xeu32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = cpu.r16(0xau32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110e3da9; continue; }
  pc = 0x110e3d32; continue;
 }
 0x110e3d32 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = 0x78u32.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x110e3da5; continue; }
  pc = 0x110e3d57; continue;
 }
 0x110e3d57 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x110e3d99; continue; }
  pc = 0x110e3d5d; continue;
 }
 0x110e3d5d => {
  pc = 0x110e3d92; continue;
 }
 0x110e3d5f => {
  { let v: u16 = cpu.r16(0xau32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110e3da9; continue; }
  pc = 0x110e3d68; continue;
 }
 0x110e3d68 => {
  { let v: u32 = cpu.edx.wrapping_add(0x78u32); cpu.edx = v; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110e3da5; continue; }
  pc = 0x110e3d70; continue;
 }
 0x110e3d70 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x110e3da5; continue; }
  pc = 0x110e3d8c; continue;
 }
 0x110e3d8c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x110e3d99; continue; }
  pc = 0x110e3d92; continue;
 }
 0x110e3d92 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xc8u32.wrapping_add(cpu.esi), v); }
  pc = 0x110e3d99; continue;
 }
 0x110e3d99 => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.edx); cpu.ecx = v; }
  cpu.push(0x110e3da5); f_11003d70(cpu);
  pc = 0x110e3da5; continue;
 }
 0x110e3da5 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xau32.wrapping_add(cpu.ebp), v); }
  pc = 0x110e3da9; continue;
 }
 0x110e3da9 => {
  { let v: u16 = cpu.r16(0xau32.wrapping_add(cpu.ebp)); cpu.edi = (cpu.edi & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.edi as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110e3e5e; continue; }
  pc = 0x110e3db6; continue;
 }
 0x110e3db6 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v: u32 = cpu.edi & 0xffffu32; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = 0x78u32.wrapping_add(cpu.ecx); cpu.esi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edi.wrapping_mul(2)); cpu.edx = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x110e3e5a; continue; }
  pc = 0x110e3ddb; continue;
 }
 0x110e3ddb => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x110e3de8; continue; }
  pc = 0x110e3de1; continue;
 }
 0x110e3de1 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xc8u32.wrapping_add(cpu.ecx), v); }
  pc = 0x110e3de8; continue;
 }
 0x110e3de8 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.esi)), cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110e3e48; continue; }
  pc = 0x110e3df2; continue;
 }
 0x110e3df2 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x10u32); cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  if cpu.zf { pc = 0x110e3e34; continue; }
  pc = 0x110e3dff; continue;
 }
 0x110e3dff => {
  { let v: u32 = cpu.r32(0x11175030u32); cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.ebp; cpu.push(0x110e3e08); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x1117505cu32); cpu.push(0x110e3e0f); cpu.call(t);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 1u32); cpu.ecx = v; }
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.ebp; cpu.push(0x110e3e1d); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175060u32); cpu.push(0x110e3e24); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175058u32); cpu.push(0x110e3e2b); cpu.call(t);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x110e3e48; continue;
 }
 0x110e3e34 => {
  { let v: u32 = cpu.add32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x111750b0u32); cpu.push(0x110e3e3e); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175058u32); cpu.push(0x110e3e45); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x110e3e48; continue;
 }
 0x110e3e48 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u16 = (cpu.edi as u16); cpu.w16(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(2)), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esi), v); }
  pc = 0x110e3e5a; continue;
 }
 0x110e3e5a => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xau32.wrapping_add(cpu.ebp), v); }
  pc = 0x110e3e5e; continue;
 }
 0x110e3e5e => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x111735c8 => {
  { let v: u32 = 0xffffffacu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x110e3d00; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111735d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111735d0); }
 let mut pc: u32 = 0x111735d0;
 loop { match pc {
 0x111735d0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x4u32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111735db(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111735db); }
 let mut pc: u32 = 0x111735db;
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
 0x111735db => {
  { let v: u32 = 0x1117c5c0u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111735f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111735f0); }
 let mut pc: u32 = 0x111735f0;
 loop { match pc {
 0x1101e110 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u16 = cpu.r16(0x10u32.wrapping_add(cpu.ebx)); cpu.edi = (cpu.edi & 0xffff0000) | v as u32; }
  { cpu.and16((cpu.edi as u16), (cpu.edi as u16)); }
  if cpu.zf { pc = 0x1101e1de; continue; }
  pc = 0x1101e126; continue;
 }
 0x1101e126 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.edi & 0xffffu32; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = 0x78u32.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edi.wrapping_mul(2)); cpu.ecx = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(2))), 0x0u16); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x1101e1d7; continue; }
  pc = 0x1101e150; continue;
 }
 0x1101e150 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x1101e15f; continue; }
  pc = 0x1101e156; continue;
 }
 0x1101e156 => {
  { let v: u16 = 0x0u16; cpu.w16(0xc8u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1101e15f; continue;
 }
 0x1101e15f => {
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.esi)), cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1101e1c5; continue; }
  pc = 0x1101e16d; continue;
 }
 0x1101e16d => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x10u32); cpu.eax = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  if cpu.zf { pc = 0x1101e1af; continue; }
  pc = 0x1101e17a; continue;
 }
 0x1101e17a => {
  { let v: u32 = cpu.r32(0x11175030u32); cpu.ebx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x1101e183); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x1117505cu32); cpu.push(0x1101e18a); cpu.call(t);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 1u32); cpu.eax = v; }
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x1101e198); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175060u32); cpu.push(0x1101e19f); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175058u32); cpu.push(0x1101e1a6); cpu.call(t);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x1101e1c5; continue;
 }
 0x1101e1af => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  let t = cpu.r32(0x111750b0u32); cpu.push(0x1101e1bb); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175058u32); cpu.push(0x1101e1c2); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x1101e1c5; continue;
 }
 0x1101e1c5 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u16 = (cpu.edi as u16); cpu.w16(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esi), v); }
  pc = 0x1101e1d7; continue;
 }
 0x1101e1d7 => {
  { let v: u16 = 0x0u16; cpu.w16(0x10u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x1101e1de; continue;
 }
 0x1101e1de => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x111735f0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  pc = 0x1101e110; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111735f8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111735f8); }
 let mut pc: u32 = 0x111735f8;
 loop { match pc {
 0x111735f8 => {
  { cpu.sub32(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11173610; continue; }
  pc = 0x11173602; continue;
 }
 0x11173602 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0x12u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x11173617; continue;
 }
 0x11173610 => {
  { let v: u32 = 0x0u32; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x11173617; continue;
 }
 0x11173617 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1103cac0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117361f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117361f); }
 let mut pc: u32 = 0x1117361f;
 loop { match pc {
 0x1117361f => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xa6u32); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117362d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117362d); }
 let mut pc: u32 = 0x1117362d;
 loop { match pc {
 0x1117362d => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xa8u32); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117363b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117363b); }
 let mut pc: u32 = 0x1117363b;
 loop { match pc {
 0x1117363b => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xaau32); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173649(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173649); }
 let mut pc: u32 = 0x11173649;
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
 0x11173649 => {
  { let v: u32 = 0x1117c5f8u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173660(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173660); }
 let mut pc: u32 = 0x11173660;
 loop { match pc {
 0x11173660 => {
  { let v: u32 = 0xffffffb8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173668(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173668); }
 let mut pc: u32 = 0x11173668;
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
 0x11173668 => {
  { let v: u32 = 0x1117c640u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173680(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173680); }
 let mut pc: u32 = 0x11173680;
 loop { match pc {
 0x11173680 => {
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173688(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173688); }
 let mut pc: u32 = 0x11173688;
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
 0x11173688 => {
  { let v: u32 = 0x1117c668u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111736a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111736a0); }
 let mut pc: u32 = 0x111736a0;
 loop { match pc {
 0x111736a0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x111736ad); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111736b1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111736b1); }
 let mut pc: u32 = 0x111736b1;
 loop { match pc {
 0x1101e110 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u16 = cpu.r16(0x10u32.wrapping_add(cpu.ebx)); cpu.edi = (cpu.edi & 0xffff0000) | v as u32; }
  { cpu.and16((cpu.edi as u16), (cpu.edi as u16)); }
  if cpu.zf { pc = 0x1101e1de; continue; }
  pc = 0x1101e126; continue;
 }
 0x1101e126 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.edi & 0xffffu32; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = 0x78u32.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edi.wrapping_mul(2)); cpu.ecx = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(2))), 0x0u16); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x1101e1d7; continue; }
  pc = 0x1101e150; continue;
 }
 0x1101e150 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x1101e15f; continue; }
  pc = 0x1101e156; continue;
 }
 0x1101e156 => {
  { let v: u16 = 0x0u16; cpu.w16(0xc8u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1101e15f; continue;
 }
 0x1101e15f => {
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.esi)), cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1101e1c5; continue; }
  pc = 0x1101e16d; continue;
 }
 0x1101e16d => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x10u32); cpu.eax = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  if cpu.zf { pc = 0x1101e1af; continue; }
  pc = 0x1101e17a; continue;
 }
 0x1101e17a => {
  { let v: u32 = cpu.r32(0x11175030u32); cpu.ebx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x1101e183); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x1117505cu32); cpu.push(0x1101e18a); cpu.call(t);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 1u32); cpu.eax = v; }
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x1101e198); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175060u32); cpu.push(0x1101e19f); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175058u32); cpu.push(0x1101e1a6); cpu.call(t);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x1101e1c5; continue;
 }
 0x1101e1af => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  let t = cpu.r32(0x111750b0u32); cpu.push(0x1101e1bb); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175058u32); cpu.push(0x1101e1c2); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x1101e1c5; continue;
 }
 0x1101e1c5 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u16 = (cpu.edi as u16); cpu.w16(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esi), v); }
  pc = 0x1101e1d7; continue;
 }
 0x1101e1d7 => {
  { let v: u16 = 0x0u16; cpu.w16(0x10u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x1101e1de; continue;
 }
 0x1101e1de => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x111736b1 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  pc = 0x1101e110; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111736bc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111736bc); }
 let mut pc: u32 = 0x111736bc;
 loop { match pc {
 0x111736bc => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x16u32); cpu.ecx = v; }
  f_1101d7c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111736c7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111736c7); }
 let mut pc: u32 = 0x111736c7;
 loop { match pc {
 0x111736c7 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101dec0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111736cf(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111736cf); }
 let mut pc: u32 = 0x111736cf;
 loop { match pc {
 0x111736cf => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x21eu32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111736dd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111736dd); }
 let mut pc: u32 = 0x111736dd;
 loop { match pc {
 0x111736dd => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x224u32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111736eb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111736eb); }
 let mut pc: u32 = 0x111736eb;
 loop { match pc {
 0x1101e110 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u16 = cpu.r16(0x10u32.wrapping_add(cpu.ebx)); cpu.edi = (cpu.edi & 0xffff0000) | v as u32; }
  { cpu.and16((cpu.edi as u16), (cpu.edi as u16)); }
  if cpu.zf { pc = 0x1101e1de; continue; }
  pc = 0x1101e126; continue;
 }
 0x1101e126 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.edi & 0xffffu32; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = 0x78u32.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edi.wrapping_mul(2)); cpu.ecx = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(2))), 0x0u16); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x1101e1d7; continue; }
  pc = 0x1101e150; continue;
 }
 0x1101e150 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x1101e15f; continue; }
  pc = 0x1101e156; continue;
 }
 0x1101e156 => {
  { let v: u16 = 0x0u16; cpu.w16(0xc8u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1101e15f; continue;
 }
 0x1101e15f => {
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.esi)), cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1101e1c5; continue; }
  pc = 0x1101e16d; continue;
 }
 0x1101e16d => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x10u32); cpu.eax = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  if cpu.zf { pc = 0x1101e1af; continue; }
  pc = 0x1101e17a; continue;
 }
 0x1101e17a => {
  { let v: u32 = cpu.r32(0x11175030u32); cpu.ebx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x1101e183); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x1117505cu32); cpu.push(0x1101e18a); cpu.call(t);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 1u32); cpu.eax = v; }
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x1101e198); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175060u32); cpu.push(0x1101e19f); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175058u32); cpu.push(0x1101e1a6); cpu.call(t);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x1101e1c5; continue;
 }
 0x1101e1af => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  let t = cpu.r32(0x111750b0u32); cpu.push(0x1101e1bb); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175058u32); cpu.push(0x1101e1c2); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x1101e1c5; continue;
 }
 0x1101e1c5 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u16 = (cpu.edi as u16); cpu.w16(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esi), v); }
  pc = 0x1101e1d7; continue;
 }
 0x1101e1d7 => {
  { let v: u16 = 0x0u16; cpu.w16(0x10u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x1101e1de; continue;
 }
 0x1101e1de => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x111736eb => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11173703; continue; }
  pc = 0x111736f5; continue;
 }
 0x111736f5 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffc4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1117370a; continue;
 }
 0x11173703 => {
  { let v: u32 = 0x0u32; cpu.w32(0xffffffc4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1117370a; continue;
 }
 0x1117370a => {
  { let v: u32 = cpu.r32(0xffffffc4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  pc = 0x1101e110; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173712(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173712); }
 let mut pc: u32 = 0x11173712;
 loop { match pc {
 0x11173712 => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x1117372a; continue; }
  pc = 0x1117371c; continue;
 }
 0x1117371c => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0x16u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11173731; continue;
 }
 0x1117372a => {
  { let v: u32 = 0x0u32; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11173731; continue;
 }
 0x11173731 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101d7c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173739(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173739); }
 let mut pc: u32 = 0x11173739;
 loop { match pc {
 0x11173739 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x1e8u32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173747(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173747); }
 let mut pc: u32 = 0x11173747;
 loop { match pc {
 0x11173747 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117374f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117374f); }
 let mut pc: u32 = 0x1117374f;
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
 0x1117374f => {
  { let v: u32 = 0x1117c690u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173760(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173760); }
 let mut pc: u32 = 0x11173760;
 loop { match pc {
 0x11173760 => {
  { let v: u32 = 0xffffff0cu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11012240(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117376b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117376b); }
 let mut pc: u32 = 0x1117376b;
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
 0x1117376b => {
  { let v: u32 = 0x1117c700u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173780(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173780); }
 let mut pc: u32 = 0x11173780;
 loop { match pc {
 0x11173780 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173788(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173788); }
 let mut pc: u32 = 0x11173788;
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
 0x11173788 => {
  { let v: u32 = 0x1117c728u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111737a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111737a0); }
 let mut pc: u32 = 0x111737a0;
 loop { match pc {
 0x111737a0 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x5cu32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111737ab(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111737ab); }
 let mut pc: u32 = 0x111737ab;
 loop { match pc {
 0x111737ab => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x111737b4); f_11162dd8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111737b6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111737b6); }
 let mut pc: u32 = 0x111737b6;
 loop { match pc {
 0x111737b6 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x111737bf); f_11162dd8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111737c1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111737c1); }
 let mut pc: u32 = 0x111737c1;
 loop { match pc {
 0x111737c1 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x111737ca); f_11162dd8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111737cc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111737cc); }
 let mut pc: u32 = 0x111737cc;
 loop { match pc {
 0x111737cc => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x111737d5); f_11162dd8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111737d7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111737d7); }
 let mut pc: u32 = 0x111737d7;
 loop { match pc {
 0x111737d7 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x111737e0); f_11162dd8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111737e2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111737e2); }
 let mut pc: u32 = 0x111737e2;
 loop { match pc {
 0x111737e2 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x111737eb); f_11162dd8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111737ed(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111737ed); }
 let mut pc: u32 = 0x111737ed;
 loop { match pc {
 0x111737ed => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x111737f6); f_11162dd8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111737f8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111737f8); }
 let mut pc: u32 = 0x111737f8;
 loop { match pc {
 0x111737f8 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11173801); f_11162dd8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173803(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173803); }
 let mut pc: u32 = 0x11173803;
 loop { match pc {
 0x11173803 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1117380c); f_11162dd8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117380e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117380e); }
 let mut pc: u32 = 0x1117380e;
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
 0x1117380e => {
  { let v: u32 = 0x1117c750u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173820(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173820); }
 let mut pc: u32 = 0x11173820;
 loop { match pc {
 0x11173820 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x5cu32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117382b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117382b); }
 let mut pc: u32 = 0x1117382b;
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
 0x1117382b => {
  { let v: u32 = 0x1117c7c0u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173840(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173840); }
 let mut pc: u32 = 0x11173840;
 loop { match pc {
 0x11173840 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11173849); f_11162dd8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117384b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117384b); }
 let mut pc: u32 = 0x1117384b;
 loop { match pc {
 0x1117384b => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11173854); f_11162dd8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173856(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173856); }
 let mut pc: u32 = 0x11173856;
 loop { match pc {
 0x11173856 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1117385f); f_11162dd8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173861(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173861); }
 let mut pc: u32 = 0x11173861;
 loop { match pc {
 0x11173861 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1117386a); f_11162dd8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117386c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117386c); }
 let mut pc: u32 = 0x1117386c;
 loop { match pc {
 0x1117386c => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11173875); f_11162dd8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173877(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173877); }
 let mut pc: u32 = 0x11173877;
 loop { match pc {
 0x11173877 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11173880); f_11162dd8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173882(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173882); }
 let mut pc: u32 = 0x11173882;
 loop { match pc {
 0x11173882 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1117388b); f_11162dd8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117388d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117388d); }
 let mut pc: u32 = 0x1117388d;
 loop { match pc {
 0x1117388d => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11173896); f_11162dd8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173898(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173898); }
 let mut pc: u32 = 0x11173898;
 loop { match pc {
 0x11173898 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x111738a1); f_11162dd8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111738a3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111738a3); }
 let mut pc: u32 = 0x111738a3;
 loop { match pc {
 0x111738a3 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x111738ac); f_11162dd8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111738ae(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111738ae); }
 let mut pc: u32 = 0x111738ae;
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
 0x111738ae => {
  { let v: u32 = 0x1117c7e8u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111738c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111738c0); }
 let mut pc: u32 = 0x111738c0;
 loop { match pc {
 0x111738c0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x74u32); cpu.ecx = v; }
  f_1112e6f0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111738cb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111738cb); }
 let mut pc: u32 = 0x111738cb;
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
 0x111738cb => {
  { let v: u32 = 0x1117c858u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111738e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111738e0); }
 let mut pc: u32 = 0x111738e0;
 loop { match pc {
 0x111738e0 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x111738e9); f_11162dd8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111738eb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111738eb); }
 let mut pc: u32 = 0x111738eb;
 loop { match pc {
 0x111738eb => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x111738f4); f_11162dd8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111738f6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111738f6); }
 let mut pc: u32 = 0x111738f6;
 loop { match pc {
 0x111738f6 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x111738ff); f_11162dd8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11173901(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11173901); }
 let mut pc: u32 = 0x11173901;
 loop { match pc {
 0x11173901 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1117390a); f_11162dd8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117390c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117390c); }
 let mut pc: u32 = 0x1117390c;
 loop { match pc {
 0x1117390c => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11173915); f_11162dd8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
