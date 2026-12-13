#![allow(warnings)]
use recomp_runtime::Cpu;
use super::*;

pub fn f_11171978(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171978); }
 let mut pc: u32 = 0x11171978;
 loop { match pc {
 0x11171978 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x17au32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171986(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171986); }
 let mut pc: u32 = 0x11171986;
 loop { match pc {
 0x11171986 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117198e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117198e); }
 let mut pc: u32 = 0x1117198e;
 loop { match pc {
 0x1117198e => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x6u32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171999(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171999); }
 let mut pc: u32 = 0x11171999;
 loop { match pc {
 0x11171999 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111719a1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111719a1); }
 let mut pc: u32 = 0x111719a1;
 loop { match pc {
 0x111719a1 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111719a9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111719a9); }
 let mut pc: u32 = 0x111719a9;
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
 0x111719a9 => {
  { let v: u32 = 0x1117a9f8u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111719c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111719c0); }
 let mut pc: u32 = 0x111719c0;
 loop { match pc {
 0x111719c0 => {
  { let v: u32 = 0xffffff54u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111719cb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111719cb); }
 let mut pc: u32 = 0x111719cb;
 loop { match pc {
 0x111719cb => {
  { let v: u32 = 0xffffff5cu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111719d6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111719d6); }
 let mut pc: u32 = 0x111719d6;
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
 0x111719d6 => {
  { let v: u32 = 0xffffff54u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x110a03a0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111719e1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111719e1); }
 let mut pc: u32 = 0x111719e1;
 loop { match pc {
 0x111719e1 => {
  { let v: u32 = 0xffffff54u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111719ec(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111719ec); }
 let mut pc: u32 = 0x111719ec;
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
 0x111719ec => {
  { let v: u32 = 0x1117aa48u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171a00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171a00); }
 let mut pc: u32 = 0x11171a00;
 loop { match pc {
 0x11171a00 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11171a0d); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171a11(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171a11); }
 let mut pc: u32 = 0x11171a11;
 loop { match pc {
 0x11171a11 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x3au32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171a1c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171a1c); }
 let mut pc: u32 = 0x11171a1c;
 loop { match pc {
 0x11171a1c => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x40u32); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171a27(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171a27); }
 let mut pc: u32 = 0x11171a27;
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
 0x11171a27 => {
  { let v: u32 = 0x1117aa88u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171a40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171a40); }
 let mut pc: u32 = 0x11171a40;
 loop { match pc {
 0x11171a40 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11171a53); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171a57(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171a57); }
 let mut pc: u32 = 0x11171a57;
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
 0x11171a57 => {
  { let v: u32 = 0x1117aac0u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171a70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171a70); }
 let mut pc: u32 = 0x11171a70;
 loop { match pc {
 0x11171a70 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11171a83); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171a87(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171a87); }
 let mut pc: u32 = 0x11171a87;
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
 0x11171a87 => {
  { let v: u32 = 0x1117aae8u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171aa0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171aa0); }
 let mut pc: u32 = 0x11171aa0;
 loop { match pc {
 0x11171aa0 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11171aad); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171ab1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171ab1); }
 let mut pc: u32 = 0x11171ab1;
 loop { match pc {
 0x11171ab1 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x138u32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171abf(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171abf); }
 let mut pc: u32 = 0x11171abf;
 loop { match pc {
 0x11171abf => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x13eu32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171acd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171acd); }
 let mut pc: u32 = 0x11171acd;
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
 0x11171acd => {
  { let v: u32 = 0x1117ab10u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171ae0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171ae0); }
 let mut pc: u32 = 0x11171ae0;
 loop { match pc {
 0x110bae60 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11171b18u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x11185664u32); cpu.edx = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.edx, cpu.ebx); }
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110baed6; continue; }
  pc = 0x110bae8f; continue;
 }
 0x110bae8f => {
  { cpu.sub32(cpu.r32(0x1acu32.wrapping_add(cpu.edx)), cpu.ebx); }
  if cpu.zf { pc = 0x110baed6; continue; }
  pc = 0x110bae97; continue;
 }
 0x110bae97 => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x2u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x3u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110baf1e; continue; }
  pc = 0x110baea9; continue;
 }
 0x110baea9 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = 0x78u32.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x110baf1b; continue; }
  pc = 0x110baece; continue;
 }
 0x110baece => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x110baf0f; continue; }
  pc = 0x110baed4; continue;
 }
 0x110baed4 => {
  pc = 0x110baf08; continue;
 }
 0x110baed6 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110baf1e; continue; }
  pc = 0x110baede; continue;
 }
 0x110baede => {
  { let v: u32 = cpu.edx.wrapping_add(0x78u32); cpu.edx = v; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110baf1b; continue; }
  pc = 0x110baee6; continue;
 }
 0x110baee6 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x110baf1b; continue; }
  pc = 0x110baf02; continue;
 }
 0x110baf02 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x110baf0f; continue; }
  pc = 0x110baf08; continue;
 }
 0x110baf08 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xc8u32.wrapping_add(cpu.edi), v); }
  pc = 0x110baf0f; continue;
 }
 0x110baf0f => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.edx); cpu.ecx = v; }
  cpu.push(0x110baf1b); f_11003d70(cpu);
  pc = 0x110baf1b; continue;
 }
 0x110baf1b => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x110baf1e; continue;
 }
 0x110baf1e => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x110baf53; continue; }
  pc = 0x110baf30; continue;
 }
 0x110baf30 => {
  { cpu.sub32(cpu.r32(0x1acu32.wrapping_add(cpu.ecx)), cpu.ebx); }
  if cpu.zf { pc = 0x110baf53; continue; }
  pc = 0x110baf38; continue;
 }
 0x110baf38 => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x2u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x3u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110baf67; continue; }
  pc = 0x110baf4a; continue;
 }
 0x110baf4a => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x110baf5c; continue;
 }
 0x110baf53 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110baf67; continue; }
  pc = 0x110baf5b; continue;
 }
 0x110baf5b => {
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x110baf5c; continue;
 }
 0x110baf5c => {
  { let v: u32 = cpu.ecx.wrapping_add(0x78u32); cpu.ecx = v; }
  cpu.push(0x110baf64); f_1100ecc0(cpu);
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x110baf67; continue;
 }
 0x110baf67 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110bafb5; continue; }
  pc = 0x110baf6f; continue;
 }
 0x110baf6f => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x78u32); cpu.edx = v; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110bafb2; continue; }
  pc = 0x110baf7d; continue;
 }
 0x110baf7d => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x110bafb2; continue; }
  pc = 0x110baf99; continue;
 }
 0x110baf99 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x110bafa6; continue; }
  pc = 0x110baf9f; continue;
 }
 0x110baf9f => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xc8u32.wrapping_add(cpu.edi), v); }
  pc = 0x110bafa6; continue;
 }
 0x110bafa6 => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.edx); cpu.ecx = v; }
  cpu.push(0x110bafb2); f_11003d70(cpu);
  pc = 0x110bafb2; continue;
 }
 0x110bafb2 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x110bafb5; continue;
 }
 0x110bafb5 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11171ae0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  pc = 0x110bae60; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171ae8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171ae8); }
 let mut pc: u32 = 0x11171ae8;
 loop { match pc {
 0x11171ae8 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171af0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171af0); }
 let mut pc: u32 = 0x11171af0;
 loop { match pc {
 0x11171af0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171af8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171af8); }
 let mut pc: u32 = 0x11171af8;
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
 0x11171af8 => {
  { let v: u32 = 0x1117ab48u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171b10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171b10); }
 let mut pc: u32 = 0x11171b10;
 loop { match pc {
 0x11171b10 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171b18(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171b18); }
 let mut pc: u32 = 0x11171b18;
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
 0x11171b18 => {
  { let v: u32 = 0x1117ab80u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171b30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171b30); }
 let mut pc: u32 = 0x11171b30;
 loop { match pc {
 0x11171b30 => {
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11171b3d); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171b41(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171b41); }
 let mut pc: u32 = 0x11171b41;
 loop { match pc {
 0x11171b41 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x3au32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171b4c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171b4c); }
 let mut pc: u32 = 0x11171b4c;
 loop { match pc {
 0x11171b4c => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x40u32); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171b57(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171b57); }
 let mut pc: u32 = 0x11171b57;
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
 0x11171b57 => {
  { let v: u32 = 0x1117aba8u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171b70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171b70); }
 let mut pc: u32 = 0x11171b70;
 loop { match pc {
 0x11171b70 => {
  { let v: u32 = 0xffffffb2u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171b78(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171b78); }
 let mut pc: u32 = 0x11171b78;
 loop { match pc {
 0x110a00c0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1117137bu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x11185664u32); cpu.edx = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.edx, cpu.ebx); }
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a0137; continue; }
  pc = 0x110a00ef; continue;
 }
 0x110a00ef => {
  { cpu.sub32(cpu.r32(0x1acu32.wrapping_add(cpu.edx)), cpu.ebx); }
  if cpu.zf { pc = 0x110a0137; continue; }
  pc = 0x110a00f7; continue;
 }
 0x110a00f7 => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x5u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x6u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110a0181; continue; }
  pc = 0x110a010a; continue;
 }
 0x110a010a => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = 0x78u32.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x110a017d; continue; }
  pc = 0x110a012f; continue;
 }
 0x110a012f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x110a0171; continue; }
  pc = 0x110a0135; continue;
 }
 0x110a0135 => {
  pc = 0x110a016a; continue;
 }
 0x110a0137 => {
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110a0181; continue; }
  pc = 0x110a0140; continue;
 }
 0x110a0140 => {
  { let v: u32 = cpu.edx.wrapping_add(0x78u32); cpu.edx = v; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110a017d; continue; }
  pc = 0x110a0148; continue;
 }
 0x110a0148 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x110a017d; continue; }
  pc = 0x110a0164; continue;
 }
 0x110a0164 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x110a0171; continue; }
  pc = 0x110a016a; continue;
 }
 0x110a016a => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xc8u32.wrapping_add(cpu.edi), v); }
  pc = 0x110a0171; continue;
 }
 0x110a0171 => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.edx); cpu.ecx = v; }
  cpu.push(0x110a017d); f_11003d70(cpu);
  pc = 0x110a017d; continue;
 }
 0x110a017d => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x2u32.wrapping_add(cpu.esi), v); }
  pc = 0x110a0181; continue;
 }
 0x110a0181 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x110a01b7; continue; }
  pc = 0x110a0193; continue;
 }
 0x110a0193 => {
  { cpu.sub32(cpu.r32(0x1acu32.wrapping_add(cpu.ecx)), cpu.ebx); }
  if cpu.zf { pc = 0x110a01b7; continue; }
  pc = 0x110a019b; continue;
 }
 0x110a019b => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x5u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x6u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110a01cd; continue; }
  pc = 0x110a01ae; continue;
 }
 0x110a01ae => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x110a01c1; continue;
 }
 0x110a01b7 => {
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110a01cd; continue; }
  pc = 0x110a01c0; continue;
 }
 0x110a01c0 => {
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x110a01c1; continue;
 }
 0x110a01c1 => {
  { let v: u32 = cpu.ecx.wrapping_add(0x78u32); cpu.ecx = v; }
  cpu.push(0x110a01c9); f_1100ecc0(cpu);
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x2u32.wrapping_add(cpu.esi), v); }
  pc = 0x110a01cd; continue;
 }
 0x110a01cd => {
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110a021d; continue; }
  pc = 0x110a01d6; continue;
 }
 0x110a01d6 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x78u32); cpu.edx = v; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110a0219; continue; }
  pc = 0x110a01e4; continue;
 }
 0x110a01e4 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x110a0219; continue; }
  pc = 0x110a0200; continue;
 }
 0x110a0200 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x110a020d; continue; }
  pc = 0x110a0206; continue;
 }
 0x110a0206 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xc8u32.wrapping_add(cpu.edi), v); }
  pc = 0x110a020d; continue;
 }
 0x110a020d => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.edx); cpu.ecx = v; }
  cpu.push(0x110a0219); f_11003d70(cpu);
  pc = 0x110a0219; continue;
 }
 0x110a0219 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x2u32.wrapping_add(cpu.esi), v); }
  pc = 0x110a021d; continue;
 }
 0x110a021d => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11171b78 => {
  { let v: u32 = 0xffffffb0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x110a00c0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171b80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171b80); }
 let mut pc: u32 = 0x11171b80;
 loop { match pc {
 0x11171b80 => {
  { let v: u32 = 0xffffffb2u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171b88(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171b88); }
 let mut pc: u32 = 0x11171b88;
 loop { match pc {
 0x11171b88 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171b90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171b90); }
 let mut pc: u32 = 0x11171b90;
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
 0x11171b90 => {
  { let v: u32 = 0x1117abe0u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171ba0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171ba0); }
 let mut pc: u32 = 0x11171ba0;
 loop { match pc {
 0x110bae60 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11171b18u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x11185664u32); cpu.edx = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.edx, cpu.ebx); }
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110baed6; continue; }
  pc = 0x110bae8f; continue;
 }
 0x110bae8f => {
  { cpu.sub32(cpu.r32(0x1acu32.wrapping_add(cpu.edx)), cpu.ebx); }
  if cpu.zf { pc = 0x110baed6; continue; }
  pc = 0x110bae97; continue;
 }
 0x110bae97 => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x2u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x3u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110baf1e; continue; }
  pc = 0x110baea9; continue;
 }
 0x110baea9 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = 0x78u32.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x110baf1b; continue; }
  pc = 0x110baece; continue;
 }
 0x110baece => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x110baf0f; continue; }
  pc = 0x110baed4; continue;
 }
 0x110baed4 => {
  pc = 0x110baf08; continue;
 }
 0x110baed6 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110baf1e; continue; }
  pc = 0x110baede; continue;
 }
 0x110baede => {
  { let v: u32 = cpu.edx.wrapping_add(0x78u32); cpu.edx = v; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110baf1b; continue; }
  pc = 0x110baee6; continue;
 }
 0x110baee6 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x110baf1b; continue; }
  pc = 0x110baf02; continue;
 }
 0x110baf02 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x110baf0f; continue; }
  pc = 0x110baf08; continue;
 }
 0x110baf08 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xc8u32.wrapping_add(cpu.edi), v); }
  pc = 0x110baf0f; continue;
 }
 0x110baf0f => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.edx); cpu.ecx = v; }
  cpu.push(0x110baf1b); f_11003d70(cpu);
  pc = 0x110baf1b; continue;
 }
 0x110baf1b => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x110baf1e; continue;
 }
 0x110baf1e => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x110baf53; continue; }
  pc = 0x110baf30; continue;
 }
 0x110baf30 => {
  { cpu.sub32(cpu.r32(0x1acu32.wrapping_add(cpu.ecx)), cpu.ebx); }
  if cpu.zf { pc = 0x110baf53; continue; }
  pc = 0x110baf38; continue;
 }
 0x110baf38 => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x2u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x3u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110baf67; continue; }
  pc = 0x110baf4a; continue;
 }
 0x110baf4a => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x110baf5c; continue;
 }
 0x110baf53 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110baf67; continue; }
  pc = 0x110baf5b; continue;
 }
 0x110baf5b => {
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x110baf5c; continue;
 }
 0x110baf5c => {
  { let v: u32 = cpu.ecx.wrapping_add(0x78u32); cpu.ecx = v; }
  cpu.push(0x110baf64); f_1100ecc0(cpu);
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x110baf67; continue;
 }
 0x110baf67 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110bafb5; continue; }
  pc = 0x110baf6f; continue;
 }
 0x110baf6f => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x78u32); cpu.edx = v; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110bafb2; continue; }
  pc = 0x110baf7d; continue;
 }
 0x110baf7d => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x110bafb2; continue; }
  pc = 0x110baf99; continue;
 }
 0x110baf99 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x110bafa6; continue; }
  pc = 0x110baf9f; continue;
 }
 0x110baf9f => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xc8u32.wrapping_add(cpu.edi), v); }
  pc = 0x110bafa6; continue;
 }
 0x110bafa6 => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.edx); cpu.ecx = v; }
  cpu.push(0x110bafb2); f_11003d70(cpu);
  pc = 0x110bafb2; continue;
 }
 0x110bafb2 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x110bafb5; continue;
 }
 0x110bafb5 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11171ba0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  pc = 0x110bae60; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171ba8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171ba8); }
 let mut pc: u32 = 0x11171ba8;
 loop { match pc {
 0x11171ba8 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171bb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171bb0); }
 let mut pc: u32 = 0x11171bb0;
 loop { match pc {
 0x11171bb0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171bb8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171bb8); }
 let mut pc: u32 = 0x11171bb8;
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
 0x11171bb8 => {
  { let v: u32 = 0x1117ac20u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171bd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171bd0); }
 let mut pc: u32 = 0x11171bd0;
 loop { match pc {
 0x11171bd0 => {
  { let v: u32 = 0xffffff86u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171bd8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171bd8); }
 let mut pc: u32 = 0x11171bd8;
 loop { match pc {
 0x11171bd8 => {
  { let v: u32 = 0xffffff84u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171be0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171be0); }
 let mut pc: u32 = 0x11171be0;
 loop { match pc {
 0x11171be0 => {
  { let v: u32 = 0xffffff8cu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171be8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171be8); }
 let mut pc: u32 = 0x11171be8;
 loop { match pc {
 0x11171be8 => {
  { let v: u32 = 0xffffff84u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034f60(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171bf0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171bf0); }
 let mut pc: u32 = 0x11171bf0;
 loop { match pc {
 0x11171bf0 => {
  { let v: u32 = 0xffffff84u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171bf8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171bf8); }
 let mut pc: u32 = 0x11171bf8;
 loop { match pc {
 0x11171bf8 => {
  { let v: u32 = 0xffffff8cu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171c00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171c00); }
 let mut pc: u32 = 0x11171c00;
 loop { match pc {
 0x11171c00 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171c08(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171c08); }
 let mut pc: u32 = 0x11171c08;
 loop { match pc {
 0x11171c08 => {
  { let v: u32 = 0xffffff86u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171c10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171c10); }
 let mut pc: u32 = 0x11171c10;
 loop { match pc {
 0x11171c10 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171c18(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171c18); }
 let mut pc: u32 = 0x11171c18;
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
 0x11171c18 => {
  { let v: u32 = 0x1117ac58u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171c30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171c30); }
 let mut pc: u32 = 0x11171c30;
 loop { match pc {
 0x11171c30 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11171c3d); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171c41(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171c41); }
 let mut pc: u32 = 0x11171c41;
 loop { match pc {
 0x11171c41 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11171c4e); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171c52(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171c52); }
 let mut pc: u32 = 0x11171c52;
 loop { match pc {
 0x11171c52 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101e1f0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171c5a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171c5a); }
 let mut pc: u32 = 0x11171c5a;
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
 0x11171c5a => {
  { let v: u32 = 0x1117acc0u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171c70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171c70); }
 let mut pc: u32 = 0x11171c70;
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
 0x11171c70 => {
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x110e3d00; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171c78(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171c78); }
 let mut pc: u32 = 0x11171c78;
 loop { match pc {
 0x11171c78 => {
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171c80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171c80); }
 let mut pc: u32 = 0x11171c80;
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
 0x11171c80 => {
  { let v: u32 = 0x1117acf8u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171c90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171c90); }
 let mut pc: u32 = 0x11171c90;
 loop { match pc {
 0x11171c90 => {
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11171c99); f_11162dd8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171c9b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171c9b); }
 let mut pc: u32 = 0x11171c9b;
 loop { match pc {
 0x11171c9b => {
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171ca3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171ca3); }
 let mut pc: u32 = 0x11171ca3;
 loop { match pc {
 0x11171ca3 => {
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xcu32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171cae(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171cae); }
 let mut pc: u32 = 0x11171cae;
 loop { match pc {
 0x110b8b40 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), cpu.ebp); }
  if cpu.zf { pc = 0x110b8b98; continue; }
  pc = 0x110b8b4a; continue;
 }
 0x110b8b4a => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110b8b6e; continue; }
  pc = 0x110b8b54; continue;
 }
 0x110b8b54 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x110b8b57; continue;
 }
 0x110b8b57 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  cpu.push(0x110b8b62); f_110ddc30(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0xcu32); cpu.ebx = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110b8b57; continue; }
  pc = 0x110b8b6d; continue;
 }
 0x110b8b6d => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x110b8b6e; continue;
 }
 0x110b8b6e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x11175030u32); cpu.edi = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x110b8b79); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x1117505cu32); cpu.push(0x110b8b80); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x110b8b85); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175054u32); cpu.push(0x110b8b8c); cpu.call(t);
  { let v: u32 = cpu.ebp; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110b8b98 => {
  { let v: u32 = cpu.ebp; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11171cae => {
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x18u32); cpu.ecx = v; }
  pc = 0x110b8b40; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171cb9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171cb9); }
 let mut pc: u32 = 0x11171cb9;
 loop { match pc {
 0x11171cb9 => {
  { let v: u32 = 0xffffffdeu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171cc1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171cc1); }
 let mut pc: u32 = 0x11171cc1;
 loop { match pc {
 0x110c58e0 => {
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
  if cpu.zf { pc = 0x110c593f; continue; }
  pc = 0x110c58f7; continue;
 }
 0x110c58f7 => {
  { cpu.sub32(cpu.r32(0x1acu32.wrapping_add(cpu.edx)), cpu.ebx); }
  if cpu.zf { pc = 0x110c593f; continue; }
  pc = 0x110c58ff; continue;
 }
 0x110c58ff => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x4u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x5u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x6u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110c5989; continue; }
  pc = 0x110c5912; continue;
 }
 0x110c5912 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = 0x78u32.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x110c5985; continue; }
  pc = 0x110c5937; continue;
 }
 0x110c5937 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x110c5979; continue; }
  pc = 0x110c593d; continue;
 }
 0x110c593d => {
  pc = 0x110c5972; continue;
 }
 0x110c593f => {
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110c5989; continue; }
  pc = 0x110c5948; continue;
 }
 0x110c5948 => {
  { let v: u32 = cpu.edx.wrapping_add(0x78u32); cpu.edx = v; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110c5985; continue; }
  pc = 0x110c5950; continue;
 }
 0x110c5950 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x110c5985; continue; }
  pc = 0x110c596c; continue;
 }
 0x110c596c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x110c5979; continue; }
  pc = 0x110c5972; continue;
 }
 0x110c5972 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xc8u32.wrapping_add(cpu.esi), v); }
  pc = 0x110c5979; continue;
 }
 0x110c5979 => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.edx); cpu.ecx = v; }
  cpu.push(0x110c5985); f_11003d70(cpu);
  pc = 0x110c5985; continue;
 }
 0x110c5985 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x2u32.wrapping_add(cpu.ebp), v); }
  pc = 0x110c5989; continue;
 }
 0x110c5989 => {
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.ebp)); cpu.edi = (cpu.edi & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.edi as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110c5a3e; continue; }
  pc = 0x110c5996; continue;
 }
 0x110c5996 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v: u32 = cpu.edi & 0xffffu32; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = 0x78u32.wrapping_add(cpu.ecx); cpu.esi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edi.wrapping_mul(2)); cpu.edx = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x110c5a3a; continue; }
  pc = 0x110c59bb; continue;
 }
 0x110c59bb => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x110c59c8; continue; }
  pc = 0x110c59c1; continue;
 }
 0x110c59c1 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xc8u32.wrapping_add(cpu.ecx), v); }
  pc = 0x110c59c8; continue;
 }
 0x110c59c8 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.esi)), cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110c5a28; continue; }
  pc = 0x110c59d2; continue;
 }
 0x110c59d2 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x10u32); cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  if cpu.zf { pc = 0x110c5a14; continue; }
  pc = 0x110c59df; continue;
 }
 0x110c59df => {
  { let v: u32 = cpu.r32(0x11175030u32); cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.ebp; cpu.push(0x110c59e8); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x1117505cu32); cpu.push(0x110c59ef); cpu.call(t);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 1u32); cpu.ecx = v; }
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.ebp; cpu.push(0x110c59fd); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175060u32); cpu.push(0x110c5a04); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175058u32); cpu.push(0x110c5a0b); cpu.call(t);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x110c5a28; continue;
 }
 0x110c5a14 => {
  { let v: u32 = cpu.add32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x111750b0u32); cpu.push(0x110c5a1e); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175058u32); cpu.push(0x110c5a25); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x110c5a28; continue;
 }
 0x110c5a28 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u16 = (cpu.edi as u16); cpu.w16(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(2)), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esi), v); }
  pc = 0x110c5a3a; continue;
 }
 0x110c5a3a => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x2u32.wrapping_add(cpu.ebp), v); }
  pc = 0x110c5a3e; continue;
 }
 0x110c5a3e => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11171cc1 => {
  { let v: u32 = 0xffffffdcu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x110c58e0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171cc9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171cc9); }
 let mut pc: u32 = 0x11171cc9;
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
 0x11171cc9 => {
  { let v: u32 = 0x1117ad28u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171ce0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171ce0); }
 let mut pc: u32 = 0x11171ce0;
 loop { match pc {
 0x11171ce0 => {
  { let v: u32 = 0xffffffdcu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11012240(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171ce8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171ce8); }
 let mut pc: u32 = 0x11171ce8;
 loop { match pc {
 0x11171ce8 => {
  { let v: u32 = cpu.r32(0xffffffd0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x4u32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171cf3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171cf3); }
 let mut pc: u32 = 0x11171cf3;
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
 0x11171cf3 => {
  { let v: u32 = 0x1117ad78u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171d00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171d00); }
 let mut pc: u32 = 0x11171d00;
 loop { match pc {
 0x11171d00 => {
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101e1f0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171d08(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171d08); }
 let mut pc: u32 = 0x11171d08;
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
 0x11171d08 => {
  { let v: u32 = 0x1117ada8u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171d20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171d20); }
 let mut pc: u32 = 0x11171d20;
 loop { match pc {
 0x11171d20 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11171d2d); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171d31(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171d31); }
 let mut pc: u32 = 0x11171d31;
 loop { match pc {
 0x11171d31 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x138u32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171d3f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171d3f); }
 let mut pc: u32 = 0x11171d3f;
 loop { match pc {
 0x11171d3f => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x13eu32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171d4d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171d4d); }
 let mut pc: u32 = 0x11171d4d;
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
 0x11171d4d => {
  { let v: u32 = 0x1117add0u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171d60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171d60); }
 let mut pc: u32 = 0x11171d60;
 loop { match pc {
 0x11171d60 => {
  { let v: u32 = 0xffffff7cu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11012240(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171d6b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171d6b); }
 let mut pc: u32 = 0x11171d6b;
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
 0x11171d6b => {
  { let v: u32 = 0x1117ae08u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171d80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171d80); }
 let mut pc: u32 = 0x11171d80;
 loop { match pc {
 0x11171d80 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11171d8d); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171d91(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171d91); }
 let mut pc: u32 = 0x11171d91;
 loop { match pc {
 0x11171d91 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x138u32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171d9f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171d9f); }
 let mut pc: u32 = 0x11171d9f;
 loop { match pc {
 0x11171d9f => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x13eu32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171dad(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171dad); }
 let mut pc: u32 = 0x11171dad;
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
 0x11171dad => {
  { let v: u32 = 0x1117ae30u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171dc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171dc0); }
 let mut pc: u32 = 0x11171dc0;
 loop { match pc {
 0x11171dc0 => {
  { let v: u32 = 0xffffffd4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11012240(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171dc8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171dc8); }
 let mut pc: u32 = 0x11171dc8;
 loop { match pc {
 0x11171dc8 => {
  { let v: u32 = cpu.r32(0xffffffd0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x4u32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171dd3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171dd3); }
 let mut pc: u32 = 0x11171dd3;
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
 0x11171dd3 => {
  { let v: u32 = 0x1117ae68u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171de0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171de0); }
 let mut pc: u32 = 0x11171de0;
 loop { match pc {
 0x11171de0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11171ded); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171df1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171df1); }
 let mut pc: u32 = 0x11171df1;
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
 0x11171df1 => {
  { let v: u32 = 0x1117ae98u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171e00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171e00); }
 let mut pc: u32 = 0x11171e00;
 loop { match pc {
 0x110bae60 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11171b18u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x11185664u32); cpu.edx = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.edx, cpu.ebx); }
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110baed6; continue; }
  pc = 0x110bae8f; continue;
 }
 0x110bae8f => {
  { cpu.sub32(cpu.r32(0x1acu32.wrapping_add(cpu.edx)), cpu.ebx); }
  if cpu.zf { pc = 0x110baed6; continue; }
  pc = 0x110bae97; continue;
 }
 0x110bae97 => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x2u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x3u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110baf1e; continue; }
  pc = 0x110baea9; continue;
 }
 0x110baea9 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = 0x78u32.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x110baf1b; continue; }
  pc = 0x110baece; continue;
 }
 0x110baece => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x110baf0f; continue; }
  pc = 0x110baed4; continue;
 }
 0x110baed4 => {
  pc = 0x110baf08; continue;
 }
 0x110baed6 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110baf1e; continue; }
  pc = 0x110baede; continue;
 }
 0x110baede => {
  { let v: u32 = cpu.edx.wrapping_add(0x78u32); cpu.edx = v; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110baf1b; continue; }
  pc = 0x110baee6; continue;
 }
 0x110baee6 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x110baf1b; continue; }
  pc = 0x110baf02; continue;
 }
 0x110baf02 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x110baf0f; continue; }
  pc = 0x110baf08; continue;
 }
 0x110baf08 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xc8u32.wrapping_add(cpu.edi), v); }
  pc = 0x110baf0f; continue;
 }
 0x110baf0f => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.edx); cpu.ecx = v; }
  cpu.push(0x110baf1b); f_11003d70(cpu);
  pc = 0x110baf1b; continue;
 }
 0x110baf1b => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x110baf1e; continue;
 }
 0x110baf1e => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x110baf53; continue; }
  pc = 0x110baf30; continue;
 }
 0x110baf30 => {
  { cpu.sub32(cpu.r32(0x1acu32.wrapping_add(cpu.ecx)), cpu.ebx); }
  if cpu.zf { pc = 0x110baf53; continue; }
  pc = 0x110baf38; continue;
 }
 0x110baf38 => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x2u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x3u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110baf67; continue; }
  pc = 0x110baf4a; continue;
 }
 0x110baf4a => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x110baf5c; continue;
 }
 0x110baf53 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110baf67; continue; }
  pc = 0x110baf5b; continue;
 }
 0x110baf5b => {
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x110baf5c; continue;
 }
 0x110baf5c => {
  { let v: u32 = cpu.ecx.wrapping_add(0x78u32); cpu.ecx = v; }
  cpu.push(0x110baf64); f_1100ecc0(cpu);
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x110baf67; continue;
 }
 0x110baf67 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110bafb5; continue; }
  pc = 0x110baf6f; continue;
 }
 0x110baf6f => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x78u32); cpu.edx = v; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110bafb2; continue; }
  pc = 0x110baf7d; continue;
 }
 0x110baf7d => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x110bafb2; continue; }
  pc = 0x110baf99; continue;
 }
 0x110baf99 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x110bafa6; continue; }
  pc = 0x110baf9f; continue;
 }
 0x110baf9f => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xc8u32.wrapping_add(cpu.edi), v); }
  pc = 0x110bafa6; continue;
 }
 0x110bafa6 => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.edx); cpu.ecx = v; }
  cpu.push(0x110bafb2); f_11003d70(cpu);
  pc = 0x110bafb2; continue;
 }
 0x110bafb2 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x110bafb5; continue;
 }
 0x110bafb5 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11171e00 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  pc = 0x110bae60; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171e08(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171e08); }
 let mut pc: u32 = 0x11171e08;
 loop { match pc {
 0x11171e08 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171e10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171e10); }
 let mut pc: u32 = 0x11171e10;
 loop { match pc {
 0x11171e10 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171e18(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171e18); }
 let mut pc: u32 = 0x11171e18;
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
 0x11171e18 => {
  { let v: u32 = 0x1117aec0u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171e30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171e30); }
 let mut pc: u32 = 0x11171e30;
 loop { match pc {
 0x11171e30 => {
  { let v: u32 = 0xffffff1cu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11012240(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171e3b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171e3b); }
 let mut pc: u32 = 0x11171e3b;
 loop { match pc {
 0x11171e3b => {
  { let v: u32 = 0xffffff36u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171e46(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171e46); }
 let mut pc: u32 = 0x11171e46;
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
 0x11171e46 => {
  { let v: u32 = 0xffffff2cu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x1102bba0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171e51(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171e51); }
 let mut pc: u32 = 0x11171e51;
 loop { match pc {
 0x11171e51 => {
  { let v: u32 = cpu.r32(0xffffff3cu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x4u32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171e5f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171e5f); }
 let mut pc: u32 = 0x11171e5f;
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
 0x11171e5f => {
  { let v: u32 = 0x1117aef8u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171e70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171e70); }
 let mut pc: u32 = 0x11171e70;
 loop { match pc {
 0x11171e70 => {
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11171e7d); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171e81(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171e81); }
 let mut pc: u32 = 0x11171e81;
 loop { match pc {
 0x11171e81 => {
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x3au32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171e8c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171e8c); }
 let mut pc: u32 = 0x11171e8c;
 loop { match pc {
 0x11171e8c => {
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x40u32); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171e97(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171e97); }
 let mut pc: u32 = 0x11171e97;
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
 0x11171e97 => {
  { let v: u32 = 0x1117af38u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171eb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171eb0); }
 let mut pc: u32 = 0x11171eb0;
 loop { match pc {
 0x11171eb0 => {
  { let v: u32 = 0xffffff6au32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171ebb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171ebb); }
 let mut pc: u32 = 0x11171ebb;
 loop { match pc {
 0x110c58e0 => {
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
  if cpu.zf { pc = 0x110c593f; continue; }
  pc = 0x110c58f7; continue;
 }
 0x110c58f7 => {
  { cpu.sub32(cpu.r32(0x1acu32.wrapping_add(cpu.edx)), cpu.ebx); }
  if cpu.zf { pc = 0x110c593f; continue; }
  pc = 0x110c58ff; continue;
 }
 0x110c58ff => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x4u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x5u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x6u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110c5989; continue; }
  pc = 0x110c5912; continue;
 }
 0x110c5912 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = 0x78u32.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x110c5985; continue; }
  pc = 0x110c5937; continue;
 }
 0x110c5937 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x110c5979; continue; }
  pc = 0x110c593d; continue;
 }
 0x110c593d => {
  pc = 0x110c5972; continue;
 }
 0x110c593f => {
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110c5989; continue; }
  pc = 0x110c5948; continue;
 }
 0x110c5948 => {
  { let v: u32 = cpu.edx.wrapping_add(0x78u32); cpu.edx = v; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110c5985; continue; }
  pc = 0x110c5950; continue;
 }
 0x110c5950 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x110c5985; continue; }
  pc = 0x110c596c; continue;
 }
 0x110c596c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x110c5979; continue; }
  pc = 0x110c5972; continue;
 }
 0x110c5972 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xc8u32.wrapping_add(cpu.esi), v); }
  pc = 0x110c5979; continue;
 }
 0x110c5979 => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.edx); cpu.ecx = v; }
  cpu.push(0x110c5985); f_11003d70(cpu);
  pc = 0x110c5985; continue;
 }
 0x110c5985 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x2u32.wrapping_add(cpu.ebp), v); }
  pc = 0x110c5989; continue;
 }
 0x110c5989 => {
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.ebp)); cpu.edi = (cpu.edi & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.edi as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110c5a3e; continue; }
  pc = 0x110c5996; continue;
 }
 0x110c5996 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v: u32 = cpu.edi & 0xffffu32; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = 0x78u32.wrapping_add(cpu.ecx); cpu.esi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edi.wrapping_mul(2)); cpu.edx = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x110c5a3a; continue; }
  pc = 0x110c59bb; continue;
 }
 0x110c59bb => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x110c59c8; continue; }
  pc = 0x110c59c1; continue;
 }
 0x110c59c1 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xc8u32.wrapping_add(cpu.ecx), v); }
  pc = 0x110c59c8; continue;
 }
 0x110c59c8 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.esi)), cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110c5a28; continue; }
  pc = 0x110c59d2; continue;
 }
 0x110c59d2 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x10u32); cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  if cpu.zf { pc = 0x110c5a14; continue; }
  pc = 0x110c59df; continue;
 }
 0x110c59df => {
  { let v: u32 = cpu.r32(0x11175030u32); cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.ebp; cpu.push(0x110c59e8); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x1117505cu32); cpu.push(0x110c59ef); cpu.call(t);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 1u32); cpu.ecx = v; }
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.ebp; cpu.push(0x110c59fd); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175060u32); cpu.push(0x110c5a04); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175058u32); cpu.push(0x110c5a0b); cpu.call(t);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x110c5a28; continue;
 }
 0x110c5a14 => {
  { let v: u32 = cpu.add32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x111750b0u32); cpu.push(0x110c5a1e); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175058u32); cpu.push(0x110c5a25); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x110c5a28; continue;
 }
 0x110c5a28 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u16 = (cpu.edi as u16); cpu.w16(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(2)), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esi), v); }
  pc = 0x110c5a3a; continue;
 }
 0x110c5a3a => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x2u32.wrapping_add(cpu.ebp), v); }
  pc = 0x110c5a3e; continue;
 }
 0x110c5a3e => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11171ebb => {
  { let v: u32 = 0xffffff68u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x110c58e0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171ec6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171ec6); }
 let mut pc: u32 = 0x11171ec6;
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
 0x11171ec6 => {
  { let v: u32 = 0x1117af70u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171ed0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171ed0); }
 let mut pc: u32 = 0x11171ed0;
 loop { match pc {
 0x11171ed0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11171edd); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171ee1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171ee1); }
 let mut pc: u32 = 0x11171ee1;
 loop { match pc {
 0x11171ee1 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x4u32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171eec(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171eec); }
 let mut pc: u32 = 0x11171eec;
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
 0x11171eec => {
  { let v: u32 = 0x1117afa0u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171f00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171f00); }
 let mut pc: u32 = 0x11171f00;
 loop { match pc {
 0x11171f00 => {
  { let v: u32 = 0xffffff40u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11012240(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171f0b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171f0b); }
 let mut pc: u32 = 0x11171f0b;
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
 0x11171f0b => {
  { let v: u32 = 0x1117afd0u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171f20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171f20); }
 let mut pc: u32 = 0x11171f20;
 loop { match pc {
 0x11171f20 => {
  { let v: u32 = 0xffffff86u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171f28(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171f28); }
 let mut pc: u32 = 0x11171f28;
 loop { match pc {
 0x11171f28 => {
  { let v: u32 = 0xffffff84u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171f30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171f30); }
 let mut pc: u32 = 0x11171f30;
 loop { match pc {
 0x11171f30 => {
  { let v: u32 = 0xffffff8cu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171f38(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171f38); }
 let mut pc: u32 = 0x11171f38;
 loop { match pc {
 0x11171f38 => {
  { let v: u32 = 0xffffff84u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034f60(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171f40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171f40); }
 let mut pc: u32 = 0x11171f40;
 loop { match pc {
 0x11171f40 => {
  { let v: u32 = 0xffffff84u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171f48(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171f48); }
 let mut pc: u32 = 0x11171f48;
 loop { match pc {
 0x11171f48 => {
  { let v: u32 = 0xffffff8cu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171f50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171f50); }
 let mut pc: u32 = 0x11171f50;
 loop { match pc {
 0x11171f50 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171f58(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171f58); }
 let mut pc: u32 = 0x11171f58;
 loop { match pc {
 0x11171f58 => {
  { let v: u32 = 0xffffff86u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171f60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171f60); }
 let mut pc: u32 = 0x11171f60;
 loop { match pc {
 0x11171f60 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171f68(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171f68); }
 let mut pc: u32 = 0x11171f68;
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
 0x11171f68 => {
  { let v: u32 = 0x1117aff8u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171f80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171f80); }
 let mut pc: u32 = 0x11171f80;
 loop { match pc {
 0x11171f80 => {
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11012240(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171f88(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171f88); }
 let mut pc: u32 = 0x11171f88;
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
 0x11171f88 => {
  { let v: u32 = 0x1117b060u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171fa0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171fa0); }
 let mut pc: u32 = 0x11171fa0;
 loop { match pc {
 0x11171fa0 => {
  { let v: u32 = 0xffffff1au32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171fab(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171fab); }
 let mut pc: u32 = 0x11171fab;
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
 0x11171fab => {
  { let v: u32 = 0xffffff10u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x1102bba0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171fb6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171fb6); }
 let mut pc: u32 = 0x11171fb6;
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
 0x11171fb6 => {
  { let v: u32 = 0x1117b088u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171fc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171fc0); }
 let mut pc: u32 = 0x11171fc0;
 loop { match pc {
 0x11171fc0 => {
  { let v: u32 = 0xffffffdeu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171fc8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171fc8); }
 let mut pc: u32 = 0x11171fc8;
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
 0x11171fc8 => {
  { let v: u32 = 0xffffffd4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x1102bba0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171fd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171fd0); }
 let mut pc: u32 = 0x11171fd0;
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
 0x11171fd0 => {
  { let v: u32 = 0x1117b0b8u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171fe0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171fe0); }
 let mut pc: u32 = 0x11171fe0;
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
 0x11171fe0 => {
  { let v: u32 = 0xffffffc0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x11035750; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171fe8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171fe8); }
 let mut pc: u32 = 0x11171fe8;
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
 0x11171fe8 => {
  { let v: u32 = 0x1117b0e8u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172000(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172000); }
 let mut pc: u32 = 0x11172000;
 loop { match pc {
 0x11172000 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x2u32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117200b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117200b); }
 let mut pc: u32 = 0x1117200b;
 loop { match pc {
 0x1117200b => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_11034de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172013(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172013); }
 let mut pc: u32 = 0x11172013;
 loop { match pc {
 0x11172013 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x16u32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117201e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117201e); }
 let mut pc: u32 = 0x1117201e;
 loop { match pc {
 0x1117201e => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x1cu32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172029(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172029); }
 let mut pc: u32 = 0x11172029;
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
 0x11172029 => {
  { let v: u32 = 0x1117b110u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172040(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172040); }
 let mut pc: u32 = 0x11172040;
 loop { match pc {
 0x11172040 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1117204d); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172051(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172051); }
 let mut pc: u32 = 0x11172051;
 loop { match pc {
 0x11172051 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x138u32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117205f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117205f); }
 let mut pc: u32 = 0x1117205f;
 loop { match pc {
 0x1117205f => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x13eu32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117206d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117206d); }
 let mut pc: u32 = 0x1117206d;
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
 0x1117206d => {
  { let v: u32 = 0x1117b150u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172080(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172080); }
 let mut pc: u32 = 0x11172080;
 loop { match pc {
 0x110bae60 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11171b18u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x11185664u32); cpu.edx = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.edx, cpu.ebx); }
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110baed6; continue; }
  pc = 0x110bae8f; continue;
 }
 0x110bae8f => {
  { cpu.sub32(cpu.r32(0x1acu32.wrapping_add(cpu.edx)), cpu.ebx); }
  if cpu.zf { pc = 0x110baed6; continue; }
  pc = 0x110bae97; continue;
 }
 0x110bae97 => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x2u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x3u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110baf1e; continue; }
  pc = 0x110baea9; continue;
 }
 0x110baea9 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = 0x78u32.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x110baf1b; continue; }
  pc = 0x110baece; continue;
 }
 0x110baece => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x110baf0f; continue; }
  pc = 0x110baed4; continue;
 }
 0x110baed4 => {
  pc = 0x110baf08; continue;
 }
 0x110baed6 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110baf1e; continue; }
  pc = 0x110baede; continue;
 }
 0x110baede => {
  { let v: u32 = cpu.edx.wrapping_add(0x78u32); cpu.edx = v; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110baf1b; continue; }
  pc = 0x110baee6; continue;
 }
 0x110baee6 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x110baf1b; continue; }
  pc = 0x110baf02; continue;
 }
 0x110baf02 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x110baf0f; continue; }
  pc = 0x110baf08; continue;
 }
 0x110baf08 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xc8u32.wrapping_add(cpu.edi), v); }
  pc = 0x110baf0f; continue;
 }
 0x110baf0f => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.edx); cpu.ecx = v; }
  cpu.push(0x110baf1b); f_11003d70(cpu);
  pc = 0x110baf1b; continue;
 }
 0x110baf1b => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x110baf1e; continue;
 }
 0x110baf1e => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x110baf53; continue; }
  pc = 0x110baf30; continue;
 }
 0x110baf30 => {
  { cpu.sub32(cpu.r32(0x1acu32.wrapping_add(cpu.ecx)), cpu.ebx); }
  if cpu.zf { pc = 0x110baf53; continue; }
  pc = 0x110baf38; continue;
 }
 0x110baf38 => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x2u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x3u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110baf67; continue; }
  pc = 0x110baf4a; continue;
 }
 0x110baf4a => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x110baf5c; continue;
 }
 0x110baf53 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110baf67; continue; }
  pc = 0x110baf5b; continue;
 }
 0x110baf5b => {
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x110baf5c; continue;
 }
 0x110baf5c => {
  { let v: u32 = cpu.ecx.wrapping_add(0x78u32); cpu.ecx = v; }
  cpu.push(0x110baf64); f_1100ecc0(cpu);
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x110baf67; continue;
 }
 0x110baf67 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110bafb5; continue; }
  pc = 0x110baf6f; continue;
 }
 0x110baf6f => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x78u32); cpu.edx = v; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110bafb2; continue; }
  pc = 0x110baf7d; continue;
 }
 0x110baf7d => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x110bafb2; continue; }
  pc = 0x110baf99; continue;
 }
 0x110baf99 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x110bafa6; continue; }
  pc = 0x110baf9f; continue;
 }
 0x110baf9f => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xc8u32.wrapping_add(cpu.edi), v); }
  pc = 0x110bafa6; continue;
 }
 0x110bafa6 => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.edx); cpu.ecx = v; }
  cpu.push(0x110bafb2); f_11003d70(cpu);
  pc = 0x110bafb2; continue;
 }
 0x110bafb2 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x110bafb5; continue;
 }
 0x110bafb5 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11172080 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  pc = 0x110bae60; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172088(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172088); }
 let mut pc: u32 = 0x11172088;
 loop { match pc {
 0x11172088 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172090(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172090); }
 let mut pc: u32 = 0x11172090;
 loop { match pc {
 0x11172090 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172098(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172098); }
 let mut pc: u32 = 0x11172098;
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
 0x11172098 => {
  { let v: u32 = 0x1117b188u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111720b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111720b0); }
 let mut pc: u32 = 0x111720b0;
 loop { match pc {
 0x111720b0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x111720bd); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111720c1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111720c1); }
 let mut pc: u32 = 0x111720c1;
 loop { match pc {
 0x111720c1 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x138u32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111720cf(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111720cf); }
 let mut pc: u32 = 0x111720cf;
 loop { match pc {
 0x111720cf => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x13eu32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111720dd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111720dd); }
 let mut pc: u32 = 0x111720dd;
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
 0x111720dd => {
  { let v: u32 = 0x1117b1c0u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111720f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111720f0); }
 let mut pc: u32 = 0x111720f0;
 loop { match pc {
 0x111720f0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x111720fd); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172101(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172101); }
 let mut pc: u32 = 0x11172101;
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
 0x11172101 => {
  { let v: u32 = 0x1117b1f8u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172110(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172110); }
 let mut pc: u32 = 0x11172110;
 loop { match pc {
 0x11172110 => {
  { let v: u32 = 0xffffff7cu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11012240(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117211b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117211b); }
 let mut pc: u32 = 0x1117211b;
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
 0x1117211b => {
  { let v: u32 = 0x1117b220u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172130(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172130); }
 let mut pc: u32 = 0x11172130;
 loop { match pc {
 0x11172130 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1117213d); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172141(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172141); }
 let mut pc: u32 = 0x11172141;
 loop { match pc {
 0x11172141 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x138u32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117214f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117214f); }
 let mut pc: u32 = 0x1117214f;
 loop { match pc {
 0x1117214f => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x13eu32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117215d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117215d); }
 let mut pc: u32 = 0x1117215d;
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
 0x1117215d => {
  { let v: u32 = 0x1117b248u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172170(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172170); }
 let mut pc: u32 = 0x11172170;
 loop { match pc {
 0x110a0520 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x111713bbu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x11185664u32); cpu.edx = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.edx, cpu.ebx); }
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a0597; continue; }
  pc = 0x110a054f; continue;
 }
 0x110a054f => {
  { cpu.sub32(cpu.r32(0x1acu32.wrapping_add(cpu.edx)), cpu.ebx); }
  if cpu.zf { pc = 0x110a0597; continue; }
  pc = 0x110a0557; continue;
 }
 0x110a0557 => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x5u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x6u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110a05e1; continue; }
  pc = 0x110a056a; continue;
 }
 0x110a056a => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = 0x78u32.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x110a05dd; continue; }
  pc = 0x110a058f; continue;
 }
 0x110a058f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x110a05d1; continue; }
  pc = 0x110a0595; continue;
 }
 0x110a0595 => {
  pc = 0x110a05ca; continue;
 }
 0x110a0597 => {
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110a05e1; continue; }
  pc = 0x110a05a0; continue;
 }
 0x110a05a0 => {
  { let v: u32 = cpu.edx.wrapping_add(0x78u32); cpu.edx = v; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110a05dd; continue; }
  pc = 0x110a05a8; continue;
 }
 0x110a05a8 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x110a05dd; continue; }
  pc = 0x110a05c4; continue;
 }
 0x110a05c4 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x110a05d1; continue; }
  pc = 0x110a05ca; continue;
 }
 0x110a05ca => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xc8u32.wrapping_add(cpu.edi), v); }
  pc = 0x110a05d1; continue;
 }
 0x110a05d1 => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.edx); cpu.ecx = v; }
  cpu.push(0x110a05dd); f_11003d70(cpu);
  pc = 0x110a05dd; continue;
 }
 0x110a05dd => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x2u32.wrapping_add(cpu.esi), v); }
  pc = 0x110a05e1; continue;
 }
 0x110a05e1 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x110a0617; continue; }
  pc = 0x110a05f3; continue;
 }
 0x110a05f3 => {
  { cpu.sub32(cpu.r32(0x1acu32.wrapping_add(cpu.ecx)), cpu.ebx); }
  if cpu.zf { pc = 0x110a0617; continue; }
  pc = 0x110a05fb; continue;
 }
 0x110a05fb => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x5u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x6u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110a062d; continue; }
  pc = 0x110a060e; continue;
 }
 0x110a060e => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x110a0621; continue;
 }
 0x110a0617 => {
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110a062d; continue; }
  pc = 0x110a0620; continue;
 }
 0x110a0620 => {
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x110a0621; continue;
 }
 0x110a0621 => {
  { let v: u32 = cpu.ecx.wrapping_add(0x78u32); cpu.ecx = v; }
  cpu.push(0x110a0629); f_1100ecc0(cpu);
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x2u32.wrapping_add(cpu.esi), v); }
  pc = 0x110a062d; continue;
 }
 0x110a062d => {
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110a067d; continue; }
  pc = 0x110a0636; continue;
 }
 0x110a0636 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x78u32); cpu.edx = v; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110a0679; continue; }
  pc = 0x110a0644; continue;
 }
 0x110a0644 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x110a0679; continue; }
  pc = 0x110a0660; continue;
 }
 0x110a0660 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x110a066d; continue; }
  pc = 0x110a0666; continue;
 }
 0x110a0666 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xc8u32.wrapping_add(cpu.edi), v); }
  pc = 0x110a066d; continue;
 }
 0x110a066d => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.edx); cpu.ecx = v; }
  cpu.push(0x110a0679); f_11003d70(cpu);
  pc = 0x110a0679; continue;
 }
 0x110a0679 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x2u32.wrapping_add(cpu.esi), v); }
  pc = 0x110a067d; continue;
 }
 0x110a067d => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11172170 => {
  { let v: u32 = 0xffffffa0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x110a0520; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172178(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172178); }
 let mut pc: u32 = 0x11172178;
 loop { match pc {
 0x11172178 => {
  { let v: u32 = 0xffffffa2u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172180(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172180); }
 let mut pc: u32 = 0x11172180;
 loop { match pc {
 0x11172180 => {
  { let v: u32 = 0xffffff7cu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117218b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117218b); }
 let mut pc: u32 = 0x1117218b;
 loop { match pc {
 0x1117218b => {
  { let v: u32 = 0xffffff92u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172193(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172193); }
 let mut pc: u32 = 0x11172193;
 loop { match pc {
 0x11172193 => {
  { let v: u32 = 0xffffff98u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117219b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117219b); }
 let mut pc: u32 = 0x1117219b;
 loop { match pc {
 0x1117219b => {
  { let v: u32 = 0xffffff7cu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1109c150(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111721a6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111721a6); }
 let mut pc: u32 = 0x111721a6;
 loop { match pc {
 0x111721a6 => {
  { let v: u32 = 0xffffff7cu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111721b1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111721b1); }
 let mut pc: u32 = 0x111721b1;
 loop { match pc {
 0x111721b1 => {
  { let v: u32 = 0xffffff92u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111721b9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111721b9); }
 let mut pc: u32 = 0x111721b9;
 loop { match pc {
 0x111721b9 => {
  { let v: u32 = 0xffffff98u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111721c1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111721c1); }
 let mut pc: u32 = 0x111721c1;
 loop { match pc {
 0x111721c1 => {
  { let v: u32 = cpu.r32(0xffffff64u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111721cc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111721cc); }
 let mut pc: u32 = 0x111721cc;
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
 0x111721cc => {
  { let v: u32 = 0xffffffacu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x1102d050; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111721d4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111721d4); }
 let mut pc: u32 = 0x111721d4;
 loop { match pc {
 0x111721d4 => {
  { let v: u32 = 0xffffffaeu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111721dc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111721dc); }
 let mut pc: u32 = 0x111721dc;
 loop { match pc {
 0x111721dc => {
  { let v: u32 = 0xffffff6cu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111721e7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111721e7); }
 let mut pc: u32 = 0x111721e7;
 loop { match pc {
 0x111721e7 => {
  { let v: u32 = 0xffffff74u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111721f2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111721f2); }
 let mut pc: u32 = 0x111721f2;
 loop { match pc {
 0x111721f2 => {
  { let v: u32 = 0xffffff6cu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034f60(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111721fd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111721fd); }
 let mut pc: u32 = 0x111721fd;
 loop { match pc {
 0x111721fd => {
  { let v: u32 = 0xffffff6cu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172208(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172208); }
 let mut pc: u32 = 0x11172208;
 loop { match pc {
 0x11172208 => {
  { let v: u32 = 0xffffff74u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172213(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172213); }
 let mut pc: u32 = 0x11172213;
 loop { match pc {
 0x11172213 => {
  { let v: u32 = cpu.r32(0xffffff64u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117221e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117221e); }
 let mut pc: u32 = 0x1117221e;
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
 0x1117221e => {
  { let v: u32 = 0x1117b280u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172230(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172230); }
 let mut pc: u32 = 0x11172230;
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
 0x11172230 => {
  { let v: u32 = 0xffffffacu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x1102d050; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172238(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172238); }
 let mut pc: u32 = 0x11172238;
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
 0x11172238 => {
  { let v: u32 = 0x1117b330u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172250(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172250); }
 let mut pc: u32 = 0x11172250;
 loop { match pc {
 0x11172250 => {
  { let v: u32 = 0xfffffc6cu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117225b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117225b); }
 let mut pc: u32 = 0x1117225b;
 loop { match pc {
 0x1117225b => {
  { let v: u32 = 0xfffffcb8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172266(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172266); }
 let mut pc: u32 = 0x11172266;
 loop { match pc {
 0x11172266 => {
  { let v: u32 = 0xfffffca0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172271(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172271); }
 let mut pc: u32 = 0x11172271;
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
 0x11172271 => {
  { let v: u32 = 0x1117b358u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172280(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172280); }
 let mut pc: u32 = 0x11172280;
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
 0x11172280 => {
  { let v: u32 = 0xfffffe50u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x1102d050; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117228b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117228b); }
 let mut pc: u32 = 0x1117228b;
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
 0x1117228b => {
  { let v: u32 = 0xfffffe08u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x1102d050; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172296(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172296); }
 let mut pc: u32 = 0x11172296;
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
 0x11172296 => {
  { let v: u32 = 0xfffffea4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x1102d050; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111722a1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111722a1); }
 let mut pc: u32 = 0x111722a1;
 loop { match pc {
 0x110a0520 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x111713bbu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x11185664u32); cpu.edx = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.edx, cpu.ebx); }
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a0597; continue; }
  pc = 0x110a054f; continue;
 }
 0x110a054f => {
  { cpu.sub32(cpu.r32(0x1acu32.wrapping_add(cpu.edx)), cpu.ebx); }
  if cpu.zf { pc = 0x110a0597; continue; }
  pc = 0x110a0557; continue;
 }
 0x110a0557 => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x5u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x6u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110a05e1; continue; }
  pc = 0x110a056a; continue;
 }
 0x110a056a => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = 0x78u32.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x110a05dd; continue; }
  pc = 0x110a058f; continue;
 }
 0x110a058f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x110a05d1; continue; }
  pc = 0x110a0595; continue;
 }
 0x110a0595 => {
  pc = 0x110a05ca; continue;
 }
 0x110a0597 => {
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110a05e1; continue; }
  pc = 0x110a05a0; continue;
 }
 0x110a05a0 => {
  { let v: u32 = cpu.edx.wrapping_add(0x78u32); cpu.edx = v; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110a05dd; continue; }
  pc = 0x110a05a8; continue;
 }
 0x110a05a8 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x110a05dd; continue; }
  pc = 0x110a05c4; continue;
 }
 0x110a05c4 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x110a05d1; continue; }
  pc = 0x110a05ca; continue;
 }
 0x110a05ca => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xc8u32.wrapping_add(cpu.edi), v); }
  pc = 0x110a05d1; continue;
 }
 0x110a05d1 => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.edx); cpu.ecx = v; }
  cpu.push(0x110a05dd); f_11003d70(cpu);
  pc = 0x110a05dd; continue;
 }
 0x110a05dd => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x2u32.wrapping_add(cpu.esi), v); }
  pc = 0x110a05e1; continue;
 }
 0x110a05e1 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x110a0617; continue; }
  pc = 0x110a05f3; continue;
 }
 0x110a05f3 => {
  { cpu.sub32(cpu.r32(0x1acu32.wrapping_add(cpu.ecx)), cpu.ebx); }
  if cpu.zf { pc = 0x110a0617; continue; }
  pc = 0x110a05fb; continue;
 }
 0x110a05fb => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x5u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x6u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110a062d; continue; }
  pc = 0x110a060e; continue;
 }
 0x110a060e => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x110a0621; continue;
 }
 0x110a0617 => {
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110a062d; continue; }
  pc = 0x110a0620; continue;
 }
 0x110a0620 => {
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x110a0621; continue;
 }
 0x110a0621 => {
  { let v: u32 = cpu.ecx.wrapping_add(0x78u32); cpu.ecx = v; }
  cpu.push(0x110a0629); f_1100ecc0(cpu);
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x2u32.wrapping_add(cpu.esi), v); }
  pc = 0x110a062d; continue;
 }
 0x110a062d => {
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110a067d; continue; }
  pc = 0x110a0636; continue;
 }
 0x110a0636 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x78u32); cpu.edx = v; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110a0679; continue; }
  pc = 0x110a0644; continue;
 }
 0x110a0644 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x110a0679; continue; }
  pc = 0x110a0660; continue;
 }
 0x110a0660 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x110a066d; continue; }
  pc = 0x110a0666; continue;
 }
 0x110a0666 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xc8u32.wrapping_add(cpu.edi), v); }
  pc = 0x110a066d; continue;
 }
 0x110a066d => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.edx); cpu.ecx = v; }
  cpu.push(0x110a0679); f_11003d70(cpu);
  pc = 0x110a0679; continue;
 }
 0x110a0679 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x2u32.wrapping_add(cpu.esi), v); }
  pc = 0x110a067d; continue;
 }
 0x110a067d => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x111722a1 => {
  { let v: u32 = 0xfffffe00u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x110a0520; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111722ac(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111722ac); }
 let mut pc: u32 = 0x111722ac;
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
 0x111722ac => {
  { let v: u32 = 0x1117b390u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111722c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111722c0); }
 let mut pc: u32 = 0x111722c0;
 loop { match pc {
 0x111722c0 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x111722cd); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111722d1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111722d1); }
 let mut pc: u32 = 0x111722d1;
 loop { match pc {
 0x111722d1 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_11034de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111722d9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111722d9); }
 let mut pc: u32 = 0x111722d9;
 loop { match pc {
 0x111722d9 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x8u32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111722e4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111722e4); }
 let mut pc: u32 = 0x111722e4;
 loop { match pc {
 0x111722e4 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x111722f1); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111722f5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111722f5); }
 let mut pc: u32 = 0x111722f5;
 loop { match pc {
 0x111722f5 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11172302); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172306(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172306); }
 let mut pc: u32 = 0x11172306;
 loop { match pc {
 0x11172306 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_11034de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117230e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117230e); }
 let mut pc: u32 = 0x1117230e;
 loop { match pc {
 0x1117230e => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x8u32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172319(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172319); }
 let mut pc: u32 = 0x11172319;
 loop { match pc {
 0x11172319 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11172326); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117232a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117232a); }
 let mut pc: u32 = 0x1117232a;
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
 0x1117232a => {
  { let v: u32 = 0x1117b3d0u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172340(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172340); }
 let mut pc: u32 = 0x11172340;
 loop { match pc {
 0x110d4c60 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x29cu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x2a0u32.wrapping_add(cpu.eax), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11172340 => {
  { let v: u32 = 0xffffffacu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x110d4c60; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172348(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172348); }
 let mut pc: u32 = 0x11172348;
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
 0x11172348 => {
  { let v: u32 = 0x1117b430u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172360(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172360); }
 let mut pc: u32 = 0x11172360;
 loop { match pc {
 0x11172360 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x2cu32); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117236b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117236b); }
 let mut pc: u32 = 0x1117236b;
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
 0x1117236b => {
  { let v: u32 = 0x1117b458u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172380(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172380); }
 let mut pc: u32 = 0x11172380;
 loop { match pc {
 0x11172380 => {
  { let v: u32 = 0xffffffd8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11012240(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172388(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172388); }
 let mut pc: u32 = 0x11172388;
 loop { match pc {
 0x11172388 => {
  { let v: u32 = 0xffffff96u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172390(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172390); }
 let mut pc: u32 = 0x11172390;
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
 0x11172390 => {
  { let v: u32 = 0xffffff8cu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x1102bba0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172398(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172398); }
 let mut pc: u32 = 0x11172398;
 loop { match pc {
 0x11172398 => {
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111723a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111723a0); }
 let mut pc: u32 = 0x111723a0;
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
 0x111723a0 => {
  { let v: u32 = 0x1117b480u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111723b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111723b0); }
 let mut pc: u32 = 0x111723b0;
 loop { match pc {
 0x111723b0 => {
  { let v: u32 = 0xffffffaeu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111723b8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111723b8); }
 let mut pc: u32 = 0x111723b8;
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
 0x111723b8 => {
  { let v: u32 = 0xffffffacu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x1102d050; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111723c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111723c0); }
 let mut pc: u32 = 0x111723c0;
 loop { match pc {
 0x111723c0 => {
  { let v: u32 = 0xffffffaeu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111723c8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111723c8); }
 let mut pc: u32 = 0x111723c8;
 loop { match pc {
 0x111723c8 => {
  { let v: u32 = cpu.r32(0xffffffa8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111723d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111723d0); }
 let mut pc: u32 = 0x111723d0;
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
 0x111723d0 => {
  { let v: u32 = 0x1117b4c0u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111723e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111723e0); }
 let mut pc: u32 = 0x111723e0;
 loop { match pc {
 0x110a0520 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x111713bbu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x11185664u32); cpu.edx = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.edx, cpu.ebx); }
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a0597; continue; }
  pc = 0x110a054f; continue;
 }
 0x110a054f => {
  { cpu.sub32(cpu.r32(0x1acu32.wrapping_add(cpu.edx)), cpu.ebx); }
  if cpu.zf { pc = 0x110a0597; continue; }
  pc = 0x110a0557; continue;
 }
 0x110a0557 => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x5u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x6u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110a05e1; continue; }
  pc = 0x110a056a; continue;
 }
 0x110a056a => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = 0x78u32.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x110a05dd; continue; }
  pc = 0x110a058f; continue;
 }
 0x110a058f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x110a05d1; continue; }
  pc = 0x110a0595; continue;
 }
 0x110a0595 => {
  pc = 0x110a05ca; continue;
 }
 0x110a0597 => {
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110a05e1; continue; }
  pc = 0x110a05a0; continue;
 }
 0x110a05a0 => {
  { let v: u32 = cpu.edx.wrapping_add(0x78u32); cpu.edx = v; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110a05dd; continue; }
  pc = 0x110a05a8; continue;
 }
 0x110a05a8 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x110a05dd; continue; }
  pc = 0x110a05c4; continue;
 }
 0x110a05c4 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x110a05d1; continue; }
  pc = 0x110a05ca; continue;
 }
 0x110a05ca => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xc8u32.wrapping_add(cpu.edi), v); }
  pc = 0x110a05d1; continue;
 }
 0x110a05d1 => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.edx); cpu.ecx = v; }
  cpu.push(0x110a05dd); f_11003d70(cpu);
  pc = 0x110a05dd; continue;
 }
 0x110a05dd => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x2u32.wrapping_add(cpu.esi), v); }
  pc = 0x110a05e1; continue;
 }
 0x110a05e1 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x110a0617; continue; }
  pc = 0x110a05f3; continue;
 }
 0x110a05f3 => {
  { cpu.sub32(cpu.r32(0x1acu32.wrapping_add(cpu.ecx)), cpu.ebx); }
  if cpu.zf { pc = 0x110a0617; continue; }
  pc = 0x110a05fb; continue;
 }
 0x110a05fb => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x5u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x6u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110a062d; continue; }
  pc = 0x110a060e; continue;
 }
 0x110a060e => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x110a0621; continue;
 }
 0x110a0617 => {
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110a062d; continue; }
  pc = 0x110a0620; continue;
 }
 0x110a0620 => {
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x110a0621; continue;
 }
 0x110a0621 => {
  { let v: u32 = cpu.ecx.wrapping_add(0x78u32); cpu.ecx = v; }
  cpu.push(0x110a0629); f_1100ecc0(cpu);
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x2u32.wrapping_add(cpu.esi), v); }
  pc = 0x110a062d; continue;
 }
 0x110a062d => {
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110a067d; continue; }
  pc = 0x110a0636; continue;
 }
 0x110a0636 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x78u32); cpu.edx = v; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110a0679; continue; }
  pc = 0x110a0644; continue;
 }
 0x110a0644 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x110a0679; continue; }
  pc = 0x110a0660; continue;
 }
 0x110a0660 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x110a066d; continue; }
  pc = 0x110a0666; continue;
 }
 0x110a0666 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xc8u32.wrapping_add(cpu.edi), v); }
  pc = 0x110a066d; continue;
 }
 0x110a066d => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.edx); cpu.ecx = v; }
  cpu.push(0x110a0679); f_11003d70(cpu);
  pc = 0x110a0679; continue;
 }
 0x110a0679 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x2u32.wrapping_add(cpu.esi), v); }
  pc = 0x110a067d; continue;
 }
 0x110a067d => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x111723e0 => {
  { let v: u32 = 0xffffffc4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x110a0520; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111723e8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111723e8); }
 let mut pc: u32 = 0x111723e8;
 loop { match pc {
 0x111723e8 => {
  { let v: u32 = 0xffffffc6u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111723f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111723f0); }
 let mut pc: u32 = 0x111723f0;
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
 0x111723f0 => {
  { let v: u32 = 0xffffffdcu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x1102d050; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111723f8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111723f8); }
 let mut pc: u32 = 0x111723f8;
 loop { match pc {
 0x111723f8 => {
  { let v: u32 = 0xffffffdeu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172400(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172400); }
 let mut pc: u32 = 0x11172400;
 loop { match pc {
 0x11172400 => {
  { let v: u32 = 0xffffffccu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172408(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172408); }
 let mut pc: u32 = 0x11172408;
 loop { match pc {
 0x11172408 => {
  { let v: u32 = 0xffffffd4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172410(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172410); }
 let mut pc: u32 = 0x11172410;
 loop { match pc {
 0x11172410 => {
  { let v: u32 = 0xffffffccu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034f60(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172418(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172418); }
 let mut pc: u32 = 0x11172418;
 loop { match pc {
 0x11172418 => {
  { let v: u32 = 0xffffffccu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172420(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172420); }
 let mut pc: u32 = 0x11172420;
 loop { match pc {
 0x11172420 => {
  { let v: u32 = 0xffffffd4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172428(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172428); }
 let mut pc: u32 = 0x11172428;
 loop { match pc {
 0x11172428 => {
  { let v: u32 = cpu.r32(0xffffffc0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172430(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172430); }
 let mut pc: u32 = 0x11172430;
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
 0x11172430 => {
  { let v: u32 = 0x1117b500u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172440(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172440); }
 let mut pc: u32 = 0x11172440;
 loop { match pc {
 0x11172440 => {
  { let v: u32 = 0xffffff4eu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117244b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117244b); }
 let mut pc: u32 = 0x1117244b;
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
 0x1117244b => {
  { let v: u32 = 0xffffff44u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x1102bba0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172456(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172456); }
 let mut pc: u32 = 0x11172456;
 loop { match pc {
 0x11172456 => {
  { let v: u32 = 0xffffffccu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d430(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117245e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117245e); }
 let mut pc: u32 = 0x1117245e;
 loop { match pc {
 0x1117245e => {
  { let v: u32 = 0xffffff9cu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172466(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172466); }
 let mut pc: u32 = 0x11172466;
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
 0x11172466 => {
  { let v: u32 = 0x1117b570u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172470(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172470); }
 let mut pc: u32 = 0x11172470;
 loop { match pc {
 0x11172470 => {
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172478(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172478); }
 let mut pc: u32 = 0x11172478;
 loop { match pc {
 0x110da390 => {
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
  if cpu.zf { pc = 0x110da3ef; continue; }
  pc = 0x110da3a7; continue;
 }
 0x110da3a7 => {
  { cpu.sub32(cpu.r32(0x1acu32.wrapping_add(cpu.edx)), cpu.ebx); }
  if cpu.zf { pc = 0x110da3ef; continue; }
  pc = 0x110da3af; continue;
 }
 0x110da3af => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x6u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x7u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = cpu.r16(0x4u32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110da439; continue; }
  pc = 0x110da3c2; continue;
 }
 0x110da3c2 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = 0x78u32.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x110da435; continue; }
  pc = 0x110da3e7; continue;
 }
 0x110da3e7 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x110da429; continue; }
  pc = 0x110da3ed; continue;
 }
 0x110da3ed => {
  pc = 0x110da422; continue;
 }
 0x110da3ef => {
  { let v: u16 = cpu.r16(0x4u32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110da439; continue; }
  pc = 0x110da3f8; continue;
 }
 0x110da3f8 => {
  { let v: u32 = cpu.edx.wrapping_add(0x78u32); cpu.edx = v; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110da435; continue; }
  pc = 0x110da400; continue;
 }
 0x110da400 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x110da435; continue; }
  pc = 0x110da41c; continue;
 }
 0x110da41c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x110da429; continue; }
  pc = 0x110da422; continue;
 }
 0x110da422 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xc8u32.wrapping_add(cpu.esi), v); }
  pc = 0x110da429; continue;
 }
 0x110da429 => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.edx); cpu.ecx = v; }
  cpu.push(0x110da435); f_11003d70(cpu);
  pc = 0x110da435; continue;
 }
 0x110da435 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x110da439; continue;
 }
 0x110da439 => {
  { let v: u16 = cpu.r16(0x4u32.wrapping_add(cpu.ebp)); cpu.edi = (cpu.edi & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.edi as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110da4ee; continue; }
  pc = 0x110da446; continue;
 }
 0x110da446 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v: u32 = cpu.edi & 0xffffu32; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = 0x78u32.wrapping_add(cpu.ecx); cpu.esi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edi.wrapping_mul(2)); cpu.edx = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x110da4ea; continue; }
  pc = 0x110da46b; continue;
 }
 0x110da46b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x110da478; continue; }
  pc = 0x110da471; continue;
 }
 0x110da471 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xc8u32.wrapping_add(cpu.ecx), v); }
  pc = 0x110da478; continue;
 }
 0x110da478 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.esi)), cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110da4d8; continue; }
  pc = 0x110da482; continue;
 }
 0x110da482 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x10u32); cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  if cpu.zf { pc = 0x110da4c4; continue; }
  pc = 0x110da48f; continue;
 }
 0x110da48f => {
  { let v: u32 = cpu.r32(0x11175030u32); cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.ebp; cpu.push(0x110da498); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x1117505cu32); cpu.push(0x110da49f); cpu.call(t);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 1u32); cpu.ecx = v; }
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.ebp; cpu.push(0x110da4ad); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175060u32); cpu.push(0x110da4b4); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175058u32); cpu.push(0x110da4bb); cpu.call(t);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x110da4d8; continue;
 }
 0x110da4c4 => {
  { let v: u32 = cpu.add32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x111750b0u32); cpu.push(0x110da4ce); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175058u32); cpu.push(0x110da4d5); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x110da4d8; continue;
 }
 0x110da4d8 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u16 = (cpu.edi as u16); cpu.w16(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(2)), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esi), v); }
  pc = 0x110da4ea; continue;
 }
 0x110da4ea => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x110da4ee; continue;
 }
 0x110da4ee => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11172478 => {
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x110da390; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172480(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172480); }
 let mut pc: u32 = 0x11172480;
 loop { match pc {
 0x11172480 => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172488(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172488); }
 let mut pc: u32 = 0x11172488;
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
 0x11172488 => {
  { let v: u32 = 0x1117b5b0u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111724a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111724a0); }
 let mut pc: u32 = 0x111724a0;
 loop { match pc {
 0x111724a0 => {
  { let v: u32 = 0xffffffd2u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111724a8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111724a8); }
 let mut pc: u32 = 0x111724a8;
 loop { match pc {
 0x111724a8 => {
  { let v: u32 = 0xffffffd0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111724b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111724b0); }
 let mut pc: u32 = 0x111724b0;
 loop { match pc {
 0x111724b0 => {
  { let v: u32 = 0xffffffe6u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111724b8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111724b8); }
 let mut pc: u32 = 0x111724b8;
 loop { match pc {
 0x111724b8 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111724c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111724c0); }
 let mut pc: u32 = 0x111724c0;
 loop { match pc {
 0x111724c0 => {
  { let v: u32 = 0xffffffd0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1109c150(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111724c8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111724c8); }
 let mut pc: u32 = 0x111724c8;
 loop { match pc {
 0x111724c8 => {
  { let v: u32 = 0xffffffd0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111724d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111724d0); }
 let mut pc: u32 = 0x111724d0;
 loop { match pc {
 0x111724d0 => {
  { let v: u32 = 0xffffffe6u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111724d8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111724d8); }
 let mut pc: u32 = 0x111724d8;
 loop { match pc {
 0x111724d8 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111724e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111724e0); }
 let mut pc: u32 = 0x111724e0;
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
 0x111724e0 => {
  { let v: u32 = 0x1117b5e8u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111724f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111724f0); }
 let mut pc: u32 = 0x111724f0;
 loop { match pc {
 0x111724f0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x8u32); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111724fb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111724fb); }
 let mut pc: u32 = 0x111724fb;
 loop { match pc {
 0x111724fb => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x2au32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172506(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172506); }
 let mut pc: u32 = 0x11172506;
 loop { match pc {
 0x11172506 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x36u32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172511(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172511); }
 let mut pc: u32 = 0x11172511;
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
 0x11172511 => {
  { let v: u32 = 0x1117b648u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172520(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172520); }
 let mut pc: u32 = 0x11172520;
 loop { match pc {
 0x110422a0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x111706f3u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x11185664u32); cpu.edx = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.edx, cpu.ebx); }
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x2u32.wrapping_add(cpu.ecx); cpu.esi = v; }
  if cpu.zf { pc = 0x11042317; continue; }
  pc = 0x110422d0; continue;
 }
 0x110422d0 => {
  { cpu.sub32(cpu.r32(0x1acu32.wrapping_add(cpu.edx)), cpu.ebx); }
  if cpu.zf { pc = 0x11042317; continue; }
  pc = 0x110422d8; continue;
 }
 0x110422d8 => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x2u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x3u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1104235f; continue; }
  pc = 0x110422ea; continue;
 }
 0x110422ea => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = 0x78u32.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x1104235c; continue; }
  pc = 0x1104230f; continue;
 }
 0x1104230f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x11042350; continue; }
  pc = 0x11042315; continue;
 }
 0x11042315 => {
  pc = 0x11042349; continue;
 }
 0x11042317 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1104235f; continue; }
  pc = 0x1104231f; continue;
 }
 0x1104231f => {
  { let v: u32 = cpu.edx.wrapping_add(0x78u32); cpu.edx = v; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1104235c; continue; }
  pc = 0x11042327; continue;
 }
 0x11042327 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x1104235c; continue; }
  pc = 0x11042343; continue;
 }
 0x11042343 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x11042350; continue; }
  pc = 0x11042349; continue;
 }
 0x11042349 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xc8u32.wrapping_add(cpu.edi), v); }
  pc = 0x11042350; continue;
 }
 0x11042350 => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.edx); cpu.ecx = v; }
  cpu.push(0x1104235c); f_11003d70(cpu);
  pc = 0x1104235c; continue;
 }
 0x1104235c => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x1104235f; continue;
 }
 0x1104235f => {
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x11042398; continue; }
  pc = 0x11042375; continue;
 }
 0x11042375 => {
  { cpu.sub32(cpu.r32(0x1acu32.wrapping_add(cpu.ecx)), cpu.ebx); }
  if cpu.zf { pc = 0x11042398; continue; }
  pc = 0x1104237d; continue;
 }
 0x1104237d => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x2u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x3u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110423ac; continue; }
  pc = 0x1104238f; continue;
 }
 0x1104238f => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x110423a1; continue;
 }
 0x11042398 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110423ac; continue; }
  pc = 0x110423a0; continue;
 }
 0x110423a0 => {
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x110423a1; continue;
 }
 0x110423a1 => {
  { let v: u32 = cpu.ecx.wrapping_add(0x78u32); cpu.ecx = v; }
  cpu.push(0x110423a9); f_1100ecc0(cpu);
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x110423ac; continue;
 }
 0x110423ac => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x11042402; continue; }
  pc = 0x110423bc; continue;
 }
 0x110423bc => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x78u32); cpu.edx = v; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110423ff; continue; }
  pc = 0x110423ca; continue;
 }
 0x110423ca => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x110423ff; continue; }
  pc = 0x110423e6; continue;
 }
 0x110423e6 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x110423f3; continue; }
  pc = 0x110423ec; continue;
 }
 0x110423ec => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xc8u32.wrapping_add(cpu.edi), v); }
  pc = 0x110423f3; continue;
 }
 0x110423f3 => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.edx); cpu.ecx = v; }
  cpu.push(0x110423ff); f_11003d70(cpu);
  pc = 0x110423ff; continue;
 }
 0x110423ff => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x11042402; continue;
 }
 0x11042402 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11172520 => {
  { let v: u32 = 0xffffff64u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x110422a0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117252b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117252b); }
 let mut pc: u32 = 0x1117252b;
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
 0x1117252b => {
  { let v: u32 = 0x1117b680u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172540(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172540); }
 let mut pc: u32 = 0x11172540;
 loop { match pc {
 0x11172540 => {
  { let v: u32 = 0xffffffb4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11012240(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172548(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172548); }
 let mut pc: u32 = 0x11172548;
 loop { match pc {
 0x11172548 => {
  { let v: u32 = cpu.r32(0xffffffb0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x4u32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172553(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172553); }
 let mut pc: u32 = 0x11172553;
 loop { match pc {
 0x11172553 => {
  { let v: u32 = cpu.r32(0xffffffb0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x4u32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117255e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117255e); }
 let mut pc: u32 = 0x1117255e;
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
 0x1117255e => {
  { let v: u32 = 0x1117b6a8u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172570(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172570); }
 let mut pc: u32 = 0x11172570;
 loop { match pc {
 0x11172570 => {
  { let v: u32 = 0xffffff78u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117257b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117257b); }
 let mut pc: u32 = 0x1117257b;
 loop { match pc {
 0x1117257b => {
  { let v: u32 = 0xffffff80u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172583(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172583); }
 let mut pc: u32 = 0x11172583;
 loop { match pc {
 0x11172583 => {
  { let v: u32 = 0xffffff78u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034f60(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117258e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117258e); }
 let mut pc: u32 = 0x1117258e;
 loop { match pc {
 0x1117258e => {
  { let v: u32 = 0xffffff78u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172599(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172599); }
 let mut pc: u32 = 0x11172599;
 loop { match pc {
 0x11172599 => {
  { let v: u32 = 0xffffff80u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111725a1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111725a1); }
 let mut pc: u32 = 0x111725a1;
 loop { match pc {
 0x111725a1 => {
  { let v: u32 = cpu.r32(0xffffff64u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111725ac(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111725ac); }
 let mut pc: u32 = 0x111725ac;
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
 0x111725ac => {
  { let v: u32 = 0xffffff78u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x1102d050; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111725b7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111725b7); }
 let mut pc: u32 = 0x111725b7;
 loop { match pc {
 0x111725b7 => {
  { let v: u32 = 0xffffff7au32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111725c2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111725c2); }
 let mut pc: u32 = 0x111725c2;
 loop { match pc {
 0x111725c2 => {
  { let v: u32 = 0xffffff68u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111725cd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111725cd); }
 let mut pc: u32 = 0x111725cd;
 loop { match pc {
 0x111725cd => {
  { let v: u32 = 0xffffff70u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111725d8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111725d8); }
 let mut pc: u32 = 0x111725d8;
 loop { match pc {
 0x111725d8 => {
  { let v: u32 = 0xffffff68u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034f60(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111725e3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111725e3); }
 let mut pc: u32 = 0x111725e3;
 loop { match pc {
 0x111725e3 => {
  { let v: u32 = 0xffffff68u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111725ee(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111725ee); }
 let mut pc: u32 = 0x111725ee;
 loop { match pc {
 0x111725ee => {
  { let v: u32 = 0xffffff70u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111725f9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111725f9); }
 let mut pc: u32 = 0x111725f9;
 loop { match pc {
 0x111725f9 => {
  { let v: u32 = cpu.r32(0xffffff64u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172604(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172604); }
 let mut pc: u32 = 0x11172604;
 loop { match pc {
 0x11172604 => {
  { let v: u32 = 0xffffff6au32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117260f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117260f); }
 let mut pc: u32 = 0x1117260f;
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
 0x1117260f => {
  { let v: u32 = 0x1117b6e0u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172620(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172620); }
 let mut pc: u32 = 0x11172620;
 loop { match pc {
 0x11172620 => {
  { let v: u32 = 0xffffffd0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172628(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172628); }
 let mut pc: u32 = 0x11172628;
 loop { match pc {
 0x11172628 => {
  { let v: u32 = 0xffffffe6u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172630(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172630); }
 let mut pc: u32 = 0x11172630;
 loop { match pc {
 0x11172630 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172638(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172638); }
 let mut pc: u32 = 0x11172638;
 loop { match pc {
 0x11172638 => {
  { let v: u32 = 0xffffffd0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1109c150(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172640(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172640); }
 let mut pc: u32 = 0x11172640;
 loop { match pc {
 0x11172640 => {
  { let v: u32 = cpu.r32(0xffffffc8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x1eau32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11172652); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172656(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172656); }
 let mut pc: u32 = 0x11172656;
 loop { match pc {
 0x11172656 => {
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x138u32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172664(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172664); }
 let mut pc: u32 = 0x11172664;
 loop { match pc {
 0x11172664 => {
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x13eu32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172672(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172672); }
 let mut pc: u32 = 0x11172672;
 loop { match pc {
 0x11172672 => {
  { let v: u32 = cpu.r32(0xffffffc8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1117267f); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172683(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172683); }
 let mut pc: u32 = 0x11172683;
 loop { match pc {
 0x11172683 => {
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_110e2f60(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117268b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117268b); }
 let mut pc: u32 = 0x1117268b;
 loop { match pc {
 0x1101e9a0 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  if cpu.zf { pc = 0x1101e9df; continue; }
  pc = 0x1101e9b0; continue;
 }
 0x1101e9b0 => {
  { cpu.sub32(cpu.r32(0x1acu32.wrapping_add(cpu.eax)), cpu.ebx); }
  if cpu.zf { pc = 0x1101e9df; continue; }
  pc = 0x1101e9b8; continue;
 }
 0x1101e9b8 => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x188u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x189u32.wrapping_add(cpu.edi), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x18au32.wrapping_add(cpu.edi), v); }
  { let v: u16 = cpu.r16(0x186u32.wrapping_add(cpu.edi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1101e9fb; continue; }
  pc = 0x1101e9d7; continue;
 }
 0x1101e9d7 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  pc = 0x1101e9ec; continue;
 }
 0x1101e9df => {
  { let v: u16 = cpu.r16(0x186u32.wrapping_add(cpu.edi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1101ea00; continue; }
  pc = 0x1101e9eb; continue;
 }
 0x1101e9eb => {
  { let v = cpu.ecx; cpu.push(v); }
  pc = 0x1101e9ec; continue;
 }
 0x1101e9ec => {
  { let v: u32 = 0x78u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  cpu.push(0x1101e9f4); f_1100ecc0(cpu);
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x186u32.wrapping_add(cpu.edi), v); }
  pc = 0x1101e9fb; continue;
 }
 0x1101e9fb => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  pc = 0x1101ea00; continue;
 }
 0x1101ea00 => {
  { let v: u16 = cpu.r16(0x186u32.wrapping_add(cpu.edi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1101ea51; continue; }
  pc = 0x1101ea0c; continue;
 }
 0x1101ea0c => {
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = 0x78u32.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x1101ea45; continue; }
  pc = 0x1101ea2c; continue;
 }
 0x1101ea2c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x1101ea39; continue; }
  pc = 0x1101ea32; continue;
 }
 0x1101ea32 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xc8u32.wrapping_add(cpu.esi), v); }
  pc = 0x1101ea39; continue;
 }
 0x1101ea39 => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.edx); cpu.ecx = v; }
  cpu.push(0x1101ea45); f_11003d70(cpu);
  pc = 0x1101ea45; continue;
 }
 0x1101ea45 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x186u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  pc = 0x1101ea51; continue;
 }
 0x1101ea51 => {
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = 0x13eu32.wrapping_add(cpu.edi); cpu.esi = v; }
  if cpu.zf { pc = 0x1101ea89; continue; }
  pc = 0x1101ea5b; continue;
 }
 0x1101ea5b => {
  { cpu.sub32(cpu.r32(0x1acu32.wrapping_add(cpu.eax)), cpu.ebx); }
  if cpu.zf { pc = 0x1101ea89; continue; }
  pc = 0x1101ea63; continue;
 }
 0x1101ea63 => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x2u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x3u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1101ea90; continue; }
  pc = 0x1101ea75; continue;
 }
 0x1101ea75 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x78u32); cpu.ecx = v; }
  cpu.push(0x1101ea84); f_1100ecc0(cpu);
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x1101ea90; continue;
 }
 0x1101ea89 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x1101ea90); f_1101cf50(cpu);
  pc = 0x1101ea90; continue;
 }
 0x1101ea90 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1101eaaa; continue; }
  pc = 0x1101ea98; continue;
 }
 0x1101ea98 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x78u32.wrapping_add(cpu.edx); cpu.ecx = v; }
  cpu.push(0x1101eaa7); f_1100ecc0(cpu);
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x1101eaaa; continue;
 }
 0x1101eaaa => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v: u32 = 0x138u32.wrapping_add(cpu.edi); cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x1101eae6; continue; }
  pc = 0x1101eab9; continue;
 }
 0x1101eab9 => {
  { cpu.sub32(cpu.r32(0x1acu32.wrapping_add(cpu.eax)), cpu.ebx); }
  if cpu.zf { pc = 0x1101eae6; continue; }
  pc = 0x1101eac1; continue;
 }
 0x1101eac1 => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x2u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x3u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1101eaed; continue; }
  pc = 0x1101ead3; continue;
 }
 0x1101ead3 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v: u32 = 0x78u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  cpu.push(0x1101eae1); f_1100ecc0(cpu);
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x1101eaed; continue;
 }
 0x1101eae6 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x1101eaed); f_1101cf50(cpu);
  pc = 0x1101eaed; continue;
 }
 0x1101eaed => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1101eb07; continue; }
  pc = 0x1101eaf5; continue;
 }
 0x1101eaf5 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.add32(cpu.ecx, 0x78u32); cpu.ecx = v; }
  cpu.push(0x1101eb04); f_1100ecc0(cpu);
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x1101eb07; continue;
 }
 0x1101eb07 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1117268b => {
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x1eau32); cpu.ecx = v; }
  pc = 0x1101e9a0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172699(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172699); }
 let mut pc: u32 = 0x11172699;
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
 0x11172699 => {
  { let v: u32 = 0x1117b778u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111726b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111726b0); }
 let mut pc: u32 = 0x111726b0;
 loop { match pc {
 0x111726b0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x138u32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111726be(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111726be); }
 let mut pc: u32 = 0x111726be;
 loop { match pc {
 0x111726be => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x13eu32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111726cc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111726cc); }
 let mut pc: u32 = 0x111726cc;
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
 0x111726cc => {
  { let v: u32 = 0x1117b7e8u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111726e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111726e0); }
 let mut pc: u32 = 0x111726e0;
 loop { match pc {
 0x111726e0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_110e2f60(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111726e8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111726e8); }
 let mut pc: u32 = 0x111726e8;
 loop { match pc {
 0x1101e9a0 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  if cpu.zf { pc = 0x1101e9df; continue; }
  pc = 0x1101e9b0; continue;
 }
 0x1101e9b0 => {
  { cpu.sub32(cpu.r32(0x1acu32.wrapping_add(cpu.eax)), cpu.ebx); }
  if cpu.zf { pc = 0x1101e9df; continue; }
  pc = 0x1101e9b8; continue;
 }
 0x1101e9b8 => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x188u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x189u32.wrapping_add(cpu.edi), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x18au32.wrapping_add(cpu.edi), v); }
  { let v: u16 = cpu.r16(0x186u32.wrapping_add(cpu.edi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1101e9fb; continue; }
  pc = 0x1101e9d7; continue;
 }
 0x1101e9d7 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  pc = 0x1101e9ec; continue;
 }
 0x1101e9df => {
  { let v: u16 = cpu.r16(0x186u32.wrapping_add(cpu.edi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1101ea00; continue; }
  pc = 0x1101e9eb; continue;
 }
 0x1101e9eb => {
  { let v = cpu.ecx; cpu.push(v); }
  pc = 0x1101e9ec; continue;
 }
 0x1101e9ec => {
  { let v: u32 = 0x78u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  cpu.push(0x1101e9f4); f_1100ecc0(cpu);
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x186u32.wrapping_add(cpu.edi), v); }
  pc = 0x1101e9fb; continue;
 }
 0x1101e9fb => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  pc = 0x1101ea00; continue;
 }
 0x1101ea00 => {
  { let v: u16 = cpu.r16(0x186u32.wrapping_add(cpu.edi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1101ea51; continue; }
  pc = 0x1101ea0c; continue;
 }
 0x1101ea0c => {
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = 0x78u32.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x1101ea45; continue; }
  pc = 0x1101ea2c; continue;
 }
 0x1101ea2c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x1101ea39; continue; }
  pc = 0x1101ea32; continue;
 }
 0x1101ea32 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xc8u32.wrapping_add(cpu.esi), v); }
  pc = 0x1101ea39; continue;
 }
 0x1101ea39 => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.edx); cpu.ecx = v; }
  cpu.push(0x1101ea45); f_11003d70(cpu);
  pc = 0x1101ea45; continue;
 }
 0x1101ea45 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x186u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  pc = 0x1101ea51; continue;
 }
 0x1101ea51 => {
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = 0x13eu32.wrapping_add(cpu.edi); cpu.esi = v; }
  if cpu.zf { pc = 0x1101ea89; continue; }
  pc = 0x1101ea5b; continue;
 }
 0x1101ea5b => {
  { cpu.sub32(cpu.r32(0x1acu32.wrapping_add(cpu.eax)), cpu.ebx); }
  if cpu.zf { pc = 0x1101ea89; continue; }
  pc = 0x1101ea63; continue;
 }
 0x1101ea63 => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x2u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x3u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1101ea90; continue; }
  pc = 0x1101ea75; continue;
 }
 0x1101ea75 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x78u32); cpu.ecx = v; }
  cpu.push(0x1101ea84); f_1100ecc0(cpu);
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x1101ea90; continue;
 }
 0x1101ea89 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x1101ea90); f_1101cf50(cpu);
  pc = 0x1101ea90; continue;
 }
 0x1101ea90 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1101eaaa; continue; }
  pc = 0x1101ea98; continue;
 }
 0x1101ea98 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x78u32.wrapping_add(cpu.edx); cpu.ecx = v; }
  cpu.push(0x1101eaa7); f_1100ecc0(cpu);
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x1101eaaa; continue;
 }
 0x1101eaaa => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v: u32 = 0x138u32.wrapping_add(cpu.edi); cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x1101eae6; continue; }
  pc = 0x1101eab9; continue;
 }
 0x1101eab9 => {
  { cpu.sub32(cpu.r32(0x1acu32.wrapping_add(cpu.eax)), cpu.ebx); }
  if cpu.zf { pc = 0x1101eae6; continue; }
  pc = 0x1101eac1; continue;
 }
 0x1101eac1 => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x2u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x3u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1101eaed; continue; }
  pc = 0x1101ead3; continue;
 }
 0x1101ead3 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v: u32 = 0x78u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  cpu.push(0x1101eae1); f_1100ecc0(cpu);
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x1101eaed; continue;
 }
 0x1101eae6 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x1101eaed); f_1101cf50(cpu);
  pc = 0x1101eaed; continue;
 }
 0x1101eaed => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1101eb07; continue; }
  pc = 0x1101eaf5; continue;
 }
 0x1101eaf5 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.add32(cpu.ecx, 0x78u32); cpu.ecx = v; }
  cpu.push(0x1101eb04); f_1100ecc0(cpu);
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x1101eb07; continue;
 }
 0x1101eb07 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x111726e8 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x1eau32); cpu.ecx = v; }
  pc = 0x1101e9a0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111726f6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111726f6); }
 let mut pc: u32 = 0x111726f6;
 loop { match pc {
 0x111726f6 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x3aeu32); cpu.ecx = v; }
  f_1101d430(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172704(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172704); }
 let mut pc: u32 = 0x11172704;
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
 0x11172704 => {
  { let v: u32 = 0x1117b818u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172710(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172710); }
 let mut pc: u32 = 0x11172710;
 loop { match pc {
 0x11172710 => {
  { let v: u32 = 0xffffff68u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117271b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117271b); }
 let mut pc: u32 = 0x1117271b;
 loop { match pc {
 0x1117271b => {
  { let v: u32 = 0xffffff70u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172726(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172726); }
 let mut pc: u32 = 0x11172726;
 loop { match pc {
 0x11172726 => {
  { let v: u32 = 0xffffff68u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034f60(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172731(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172731); }
 let mut pc: u32 = 0x11172731;
 loop { match pc {
 0x11172731 => {
  { let v: u32 = 0xffffff68u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117273c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117273c); }
 let mut pc: u32 = 0x1117273c;
 loop { match pc {
 0x110a0520 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x111713bbu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x11185664u32); cpu.edx = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.edx, cpu.ebx); }
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a0597; continue; }
  pc = 0x110a054f; continue;
 }
 0x110a054f => {
  { cpu.sub32(cpu.r32(0x1acu32.wrapping_add(cpu.edx)), cpu.ebx); }
  if cpu.zf { pc = 0x110a0597; continue; }
  pc = 0x110a0557; continue;
 }
 0x110a0557 => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x5u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x6u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110a05e1; continue; }
  pc = 0x110a056a; continue;
 }
 0x110a056a => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = 0x78u32.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x110a05dd; continue; }
  pc = 0x110a058f; continue;
 }
 0x110a058f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x110a05d1; continue; }
  pc = 0x110a0595; continue;
 }
 0x110a0595 => {
  pc = 0x110a05ca; continue;
 }
 0x110a0597 => {
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110a05e1; continue; }
  pc = 0x110a05a0; continue;
 }
 0x110a05a0 => {
  { let v: u32 = cpu.edx.wrapping_add(0x78u32); cpu.edx = v; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110a05dd; continue; }
  pc = 0x110a05a8; continue;
 }
 0x110a05a8 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x110a05dd; continue; }
  pc = 0x110a05c4; continue;
 }
 0x110a05c4 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x110a05d1; continue; }
  pc = 0x110a05ca; continue;
 }
 0x110a05ca => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xc8u32.wrapping_add(cpu.edi), v); }
  pc = 0x110a05d1; continue;
 }
 0x110a05d1 => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.edx); cpu.ecx = v; }
  cpu.push(0x110a05dd); f_11003d70(cpu);
  pc = 0x110a05dd; continue;
 }
 0x110a05dd => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x2u32.wrapping_add(cpu.esi), v); }
  pc = 0x110a05e1; continue;
 }
 0x110a05e1 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x110a0617; continue; }
  pc = 0x110a05f3; continue;
 }
 0x110a05f3 => {
  { cpu.sub32(cpu.r32(0x1acu32.wrapping_add(cpu.ecx)), cpu.ebx); }
  if cpu.zf { pc = 0x110a0617; continue; }
  pc = 0x110a05fb; continue;
 }
 0x110a05fb => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x5u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x6u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110a062d; continue; }
  pc = 0x110a060e; continue;
 }
 0x110a060e => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x110a0621; continue;
 }
 0x110a0617 => {
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110a062d; continue; }
  pc = 0x110a0620; continue;
 }
 0x110a0620 => {
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x110a0621; continue;
 }
 0x110a0621 => {
  { let v: u32 = cpu.ecx.wrapping_add(0x78u32); cpu.ecx = v; }
  cpu.push(0x110a0629); f_1100ecc0(cpu);
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x2u32.wrapping_add(cpu.esi), v); }
  pc = 0x110a062d; continue;
 }
 0x110a062d => {
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110a067d; continue; }
  pc = 0x110a0636; continue;
 }
 0x110a0636 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x78u32); cpu.edx = v; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110a0679; continue; }
  pc = 0x110a0644; continue;
 }
 0x110a0644 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x110a0679; continue; }
  pc = 0x110a0660; continue;
 }
 0x110a0660 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x110a066d; continue; }
  pc = 0x110a0666; continue;
 }
 0x110a0666 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xc8u32.wrapping_add(cpu.edi), v); }
  pc = 0x110a066d; continue;
 }
 0x110a066d => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.edx); cpu.ecx = v; }
  cpu.push(0x110a0679); f_11003d70(cpu);
  pc = 0x110a0679; continue;
 }
 0x110a0679 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x2u32.wrapping_add(cpu.esi), v); }
  pc = 0x110a067d; continue;
 }
 0x110a067d => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1117273c => {
  { let v: u32 = 0xffffff4cu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x110a0520; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172747(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172747); }
 let mut pc: u32 = 0x11172747;
 loop { match pc {
 0x11172747 => {
  { let v: u32 = 0xffffff78u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172752(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172752); }
 let mut pc: u32 = 0x11172752;
 loop { match pc {
 0x11172752 => {
  { let v: u32 = 0xffffff8eu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117275a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117275a); }
 let mut pc: u32 = 0x1117275a;
 loop { match pc {
 0x1117275a => {
  { let v: u32 = 0xffffff94u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172762(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172762); }
 let mut pc: u32 = 0x11172762;
 loop { match pc {
 0x11172762 => {
  { let v: u32 = 0xffffff78u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1109c150(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117276d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117276d); }
 let mut pc: u32 = 0x1117276d;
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
 0x1117276d => {
  { let v: u32 = 0x1117b850u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172780(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172780); }
 let mut pc: u32 = 0x11172780;
 loop { match pc {
 0x11172780 => {
  { let v: u32 = 0xffffff98u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172788(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172788); }
 let mut pc: u32 = 0x11172788;
 loop { match pc {
 0x11172788 => {
  { let v: u32 = 0xffffffa0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172790(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172790); }
 let mut pc: u32 = 0x11172790;
 loop { match pc {
 0x11172790 => {
  { let v: u32 = 0xffffff98u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034f60(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11172798(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11172798); }
 let mut pc: u32 = 0x11172798;
 loop { match pc {
 0x11172798 => {
  { let v: u32 = 0xffffff98u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111727a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111727a0); }
 let mut pc: u32 = 0x111727a0;
 loop { match pc {
 0x111727a0 => {
  { let v: u32 = 0xffffffb2u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111727a8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111727a8); }
 let mut pc: u32 = 0x111727a8;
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
 0x111727a8 => {
  { let v: u32 = 0xffffffa8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x1102bba0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111727b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111727b0); }
 let mut pc: u32 = 0x111727b0;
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
 0x111727b0 => {
  { let v: u32 = 0x1117b8b8u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111727c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111727c0); }
 let mut pc: u32 = 0x111727c0;
 loop { match pc {
 0x111727c0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x111727cd); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111727d1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111727d1); }
 let mut pc: u32 = 0x111727d1;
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
 0x111727d1 => {
  { let v: u32 = 0x1117b908u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111727e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111727e0); }
 let mut pc: u32 = 0x111727e0;
 loop { match pc {
 0x110bae60 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11171b18u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x11185664u32); cpu.edx = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.edx, cpu.ebx); }
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110baed6; continue; }
  pc = 0x110bae8f; continue;
 }
 0x110bae8f => {
  { cpu.sub32(cpu.r32(0x1acu32.wrapping_add(cpu.edx)), cpu.ebx); }
  if cpu.zf { pc = 0x110baed6; continue; }
  pc = 0x110bae97; continue;
 }
 0x110bae97 => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x2u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x3u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110baf1e; continue; }
  pc = 0x110baea9; continue;
 }
 0x110baea9 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = 0x78u32.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x110baf1b; continue; }
  pc = 0x110baece; continue;
 }
 0x110baece => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x110baf0f; continue; }
  pc = 0x110baed4; continue;
 }
 0x110baed4 => {
  pc = 0x110baf08; continue;
 }
 0x110baed6 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110baf1e; continue; }
  pc = 0x110baede; continue;
 }
 0x110baede => {
  { let v: u32 = cpu.edx.wrapping_add(0x78u32); cpu.edx = v; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110baf1b; continue; }
  pc = 0x110baee6; continue;
 }
 0x110baee6 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x110baf1b; continue; }
  pc = 0x110baf02; continue;
 }
 0x110baf02 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x110baf0f; continue; }
  pc = 0x110baf08; continue;
 }
 0x110baf08 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xc8u32.wrapping_add(cpu.edi), v); }
  pc = 0x110baf0f; continue;
 }
 0x110baf0f => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.edx); cpu.ecx = v; }
  cpu.push(0x110baf1b); f_11003d70(cpu);
  pc = 0x110baf1b; continue;
 }
 0x110baf1b => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x110baf1e; continue;
 }
 0x110baf1e => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x110baf53; continue; }
  pc = 0x110baf30; continue;
 }
 0x110baf30 => {
  { cpu.sub32(cpu.r32(0x1acu32.wrapping_add(cpu.ecx)), cpu.ebx); }
  if cpu.zf { pc = 0x110baf53; continue; }
  pc = 0x110baf38; continue;
 }
 0x110baf38 => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x2u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x3u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110baf67; continue; }
  pc = 0x110baf4a; continue;
 }
 0x110baf4a => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x110baf5c; continue;
 }
 0x110baf53 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110baf67; continue; }
  pc = 0x110baf5b; continue;
 }
 0x110baf5b => {
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x110baf5c; continue;
 }
 0x110baf5c => {
  { let v: u32 = cpu.ecx.wrapping_add(0x78u32); cpu.ecx = v; }
  cpu.push(0x110baf64); f_1100ecc0(cpu);
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x110baf67; continue;
 }
 0x110baf67 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110bafb5; continue; }
  pc = 0x110baf6f; continue;
 }
 0x110baf6f => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x78u32); cpu.edx = v; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110bafb2; continue; }
  pc = 0x110baf7d; continue;
 }
 0x110baf7d => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x110bafb2; continue; }
  pc = 0x110baf99; continue;
 }
 0x110baf99 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x110bafa6; continue; }
  pc = 0x110baf9f; continue;
 }
 0x110baf9f => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xc8u32.wrapping_add(cpu.edi), v); }
  pc = 0x110bafa6; continue;
 }
 0x110bafa6 => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.edx); cpu.ecx = v; }
  cpu.push(0x110bafb2); f_11003d70(cpu);
  pc = 0x110bafb2; continue;
 }
 0x110bafb2 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x110bafb5; continue;
 }
 0x110bafb5 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x111727e0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  pc = 0x110bae60; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111727e8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111727e8); }
 let mut pc: u32 = 0x111727e8;
 loop { match pc {
 0x111727e8 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x26u32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111727f3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111727f3); }
 let mut pc: u32 = 0x111727f3;
 loop { match pc {
 0x111727f3 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x32u32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
