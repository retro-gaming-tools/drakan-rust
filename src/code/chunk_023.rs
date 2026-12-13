#![allow(warnings)]
use recomp_runtime::Cpu;
use super::*;

pub fn f_1116fa6f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fa6f); }
 let mut pc: u32 = 0x1116fa6f;
 loop { match pc {
 0x1116fa6f => {
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x54u32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fa7a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fa7a); }
 let mut pc: u32 = 0x1116fa7a;
 loop { match pc {
 0x1116fa7a => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1116fa87); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fa8b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fa8b); }
 let mut pc: u32 = 0x1116fa8b;
 loop { match pc {
 0x1116fa8b => {
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101e1f0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fa93(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fa93); }
 let mut pc: u32 = 0x1116fa93;
 loop { match pc {
 0x1116fa93 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1116faa0); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116faa4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116faa4); }
 let mut pc: u32 = 0x1116faa4;
 loop { match pc {
 0x1116faa4 => {
  { let v: u32 = cpu.r32(0xffffffacu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffa8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1116fab1); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fab5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fab5); }
 let mut pc: u32 = 0x1116fab5;
 loop { match pc {
 0x1116fab5 => {
  { let v: u32 = cpu.r32(0xffffffa8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101d590(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fabd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fabd); }
 let mut pc: u32 = 0x1116fabd;
 loop { match pc {
 0x1116fabd => {
  { let v: u32 = cpu.r32(0xffffffa8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xab2u32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116facb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116facb); }
 let mut pc: u32 = 0x1116facb;
 loop { match pc {
 0x1116facb => {
  { let v: u32 = cpu.r32(0xffffffa8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xabeu32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fad9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fad9); }
 let mut pc: u32 = 0x1116fad9;
 loop { match pc {
 0x1116fad9 => {
  { let v: u32 = cpu.r32(0xffffffa8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xacau32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fae7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fae7); }
 let mut pc: u32 = 0x1116fae7;
 loop { match pc {
 0x1116fae7 => {
  { let v: u32 = cpu.r32(0xffffffa8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xad6u32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116faf5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116faf5); }
 let mut pc: u32 = 0x1116faf5;
 loop { match pc {
 0x1116faf5 => {
  { let v: u32 = cpu.r32(0xffffffa8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xae2u32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fb03(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fb03); }
 let mut pc: u32 = 0x1116fb03;
 loop { match pc {
 0x1116fb03 => {
  { let v: u32 = cpu.r32(0xffffffa8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xaeeu32); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fb11(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fb11); }
 let mut pc: u32 = 0x1116fb11;
 loop { match pc {
 0x1116fb11 => {
  { let v: u32 = cpu.r32(0xffffffa8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xaf0u32); cpu.ecx = v; }
  f_1101d430(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fb1f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fb1f); }
 let mut pc: u32 = 0x1116fb1f;
 loop { match pc {
 0x1116fb1f => {
  { let v = 0x1101d430u32; cpu.push(v); }
  { let v = 0x5u32; cpu.push(v); }
  { let v = 0x1eu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffa8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0xb0eu32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116fb36); f_11162c62(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fb37(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fb37); }
 let mut pc: u32 = 0x1116fb37;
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
 0x1116fb37 => {
  { let v: u32 = cpu.r32(0xffffffa8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0xba4u32); cpu.ecx = v; }
  pc = 0x1101dce0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fb45(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fb45); }
 let mut pc: u32 = 0x1116fb45;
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
 0x1116fb45 => {
  { let v: u32 = cpu.r32(0xffffffa8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0xbc8u32); cpu.ecx = v; }
  pc = 0x1101dce0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fb53(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fb53); }
 let mut pc: u32 = 0x1116fb53;
 loop { match pc {
 0x1116fb53 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1116fb60); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fb64(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fb64); }
 let mut pc: u32 = 0x1116fb64;
 loop { match pc {
 0x1116fb64 => {
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x3au32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fb6f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fb6f); }
 let mut pc: u32 = 0x1116fb6f;
 loop { match pc {
 0x1116fb6f => {
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x40u32); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fb7a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fb7a); }
 let mut pc: u32 = 0x1116fb7a;
 loop { match pc {
 0x1116fb7a => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1116fb87); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fb8b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fb8b); }
 let mut pc: u32 = 0x1116fb8b;
 loop { match pc {
 0x1116fb8b => {
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x3au32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fb96(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fb96); }
 let mut pc: u32 = 0x1116fb96;
 loop { match pc {
 0x1116fb96 => {
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x40u32); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fba1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fba1); }
 let mut pc: u32 = 0x1116fba1;
 loop { match pc {
 0x1116fba1 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1116fbae); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fbb2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fbb2); }
 let mut pc: u32 = 0x1116fbb2;
 loop { match pc {
 0x1116fbb2 => {
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x3au32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fbbd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fbbd); }
 let mut pc: u32 = 0x1116fbbd;
 loop { match pc {
 0x1116fbbd => {
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x40u32); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fbc8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fbc8); }
 let mut pc: u32 = 0x1116fbc8;
 loop { match pc {
 0x1116fbc8 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1116fbd5); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fbd9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fbd9); }
 let mut pc: u32 = 0x1116fbd9;
 loop { match pc {
 0x1116fbd9 => {
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x3au32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fbe4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fbe4); }
 let mut pc: u32 = 0x1116fbe4;
 loop { match pc {
 0x1116fbe4 => {
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x40u32); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fbef(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fbef); }
 let mut pc: u32 = 0x1116fbef;
 loop { match pc {
 0x1116fbef => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1116fbfc); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fc00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fc00); }
 let mut pc: u32 = 0x1116fc00;
 loop { match pc {
 0x1116fc00 => {
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x3au32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fc0b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fc0b); }
 let mut pc: u32 = 0x1116fc0b;
 loop { match pc {
 0x1116fc0b => {
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x40u32); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fc16(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fc16); }
 let mut pc: u32 = 0x1116fc16;
 loop { match pc {
 0x1116fc16 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1116fc23); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fc27(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fc27); }
 let mut pc: u32 = 0x1116fc27;
 loop { match pc {
 0x1116fc27 => {
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x3au32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fc32(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fc32); }
 let mut pc: u32 = 0x1116fc32;
 loop { match pc {
 0x1116fc32 => {
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x40u32); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fc3d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fc3d); }
 let mut pc: u32 = 0x1116fc3d;
 loop { match pc {
 0x1116fc3d => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1116fc4a); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fc4e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fc4e); }
 let mut pc: u32 = 0x1116fc4e;
 loop { match pc {
 0x1116fc4e => {
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x3au32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fc59(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fc59); }
 let mut pc: u32 = 0x1116fc59;
 loop { match pc {
 0x1116fc59 => {
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x40u32); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fc64(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fc64); }
 let mut pc: u32 = 0x1116fc64;
 loop { match pc {
 0x1116fc64 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1116fc71); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fc75(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fc75); }
 let mut pc: u32 = 0x1116fc75;
 loop { match pc {
 0x1116fc75 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1116fc82); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fc86(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fc86); }
 let mut pc: u32 = 0x1116fc86;
 loop { match pc {
 0x1116fc86 => {
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x138u32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fc94(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fc94); }
 let mut pc: u32 = 0x1116fc94;
 loop { match pc {
 0x1116fc94 => {
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x13eu32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fca2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fca2); }
 let mut pc: u32 = 0x1116fca2;
 loop { match pc {
 0x1101e750 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x1101e793; continue; }
  pc = 0x1101e761; continue;
 }
 0x1101e761 => {
  { cpu.sub32(cpu.r32(0x1acu32.wrapping_add(cpu.ecx)), cpu.ebx); }
  if cpu.zf { pc = 0x1101e793; continue; }
  pc = 0x1101e769; continue;
 }
 0x1101e769 => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x140u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x141u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x142u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = cpu.r16(0x13eu32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1101e7af; continue; }
  pc = 0x1101e788; continue;
 }
 0x1101e788 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v: u32 = 0x78u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  pc = 0x1101e7a3; continue;
 }
 0x1101e793 => {
  { let v: u16 = cpu.r16(0x13eu32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1101e7af; continue; }
  pc = 0x1101e79f; continue;
 }
 0x1101e79f => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x78u32); cpu.ecx = v; }
  pc = 0x1101e7a3; continue;
 }
 0x1101e7a3 => {
  cpu.push(0x1101e7a8); f_1100ecc0(cpu);
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x13eu32.wrapping_add(cpu.esi), v); }
  pc = 0x1101e7af; continue;
 }
 0x1101e7af => {
  { let v: u16 = cpu.r16(0x13eu32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1101e805; continue; }
  pc = 0x1101e7bb; continue;
 }
 0x1101e7bb => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x78u32); cpu.edx = v; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1101e7fe; continue; }
  pc = 0x1101e7c9; continue;
 }
 0x1101e7c9 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x1101e7fe; continue; }
  pc = 0x1101e7e5; continue;
 }
 0x1101e7e5 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x1101e7f2; continue; }
  pc = 0x1101e7eb; continue;
 }
 0x1101e7eb => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xc8u32.wrapping_add(cpu.edi), v); }
  pc = 0x1101e7f2; continue;
 }
 0x1101e7f2 => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.edx); cpu.ecx = v; }
  cpu.push(0x1101e7fe); f_11003d70(cpu);
  pc = 0x1101e7fe; continue;
 }
 0x1101e7fe => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x13eu32.wrapping_add(cpu.esi), v); }
  pc = 0x1101e805; continue;
 }
 0x1101e805 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.ebx); }
  if cpu.zf { pc = 0x1101e847; continue; }
  pc = 0x1101e80f; continue;
 }
 0x1101e80f => {
  { cpu.sub32(cpu.r32(0x1acu32.wrapping_add(cpu.edx)), cpu.ebx); }
  if cpu.zf { pc = 0x1101e847; continue; }
  pc = 0x1101e817; continue;
 }
 0x1101e817 => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x13au32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x13bu32.wrapping_add(cpu.esi), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x13cu32.wrapping_add(cpu.esi), v); }
  { let v: u16 = cpu.r16(0x138u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1101e897; continue; }
  pc = 0x1101e836; continue;
 }
 0x1101e836 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x78u32); cpu.ecx = v; }
  cpu.push(0x1101e845); f_1100ecc0(cpu);
  pc = 0x1101e890; continue;
 }
 0x1101e847 => {
  { let v: u16 = cpu.r16(0x138u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1101e897; continue; }
  pc = 0x1101e853; continue;
 }
 0x1101e853 => {
  { let v: u32 = cpu.edx.wrapping_add(0x78u32); cpu.edx = v; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1101e890; continue; }
  pc = 0x1101e85b; continue;
 }
 0x1101e85b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x1101e890; continue; }
  pc = 0x1101e877; continue;
 }
 0x1101e877 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x1101e884; continue; }
  pc = 0x1101e87d; continue;
 }
 0x1101e87d => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xc8u32.wrapping_add(cpu.edi), v); }
  pc = 0x1101e884; continue;
 }
 0x1101e884 => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.edx); cpu.ecx = v; }
  cpu.push(0x1101e890); f_11003d70(cpu);
  pc = 0x1101e890; continue;
 }
 0x1101e890 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x138u32.wrapping_add(cpu.esi), v); }
  pc = 0x1101e897; continue;
 }
 0x1101e897 => {
  { let v: u16 = cpu.r16(0x138u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1101e8ed; continue; }
  pc = 0x1101e8a3; continue;
 }
 0x1101e8a3 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x78u32); cpu.edx = v; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1101e8e6; continue; }
  pc = 0x1101e8b1; continue;
 }
 0x1101e8b1 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x1101e8e6; continue; }
  pc = 0x1101e8cd; continue;
 }
 0x1101e8cd => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x1101e8da; continue; }
  pc = 0x1101e8d3; continue;
 }
 0x1101e8d3 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xc8u32.wrapping_add(cpu.edi), v); }
  pc = 0x1101e8da; continue;
 }
 0x1101e8da => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.edx); cpu.ecx = v; }
  cpu.push(0x1101e8e6); f_11003d70(cpu);
  pc = 0x1101e8e6; continue;
 }
 0x1101e8e6 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x138u32.wrapping_add(cpu.esi), v); }
  pc = 0x1101e8ed; continue;
 }
 0x1101e8ed => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116fca2 => {
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  pc = 0x1101e750; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fcaa(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fcaa); }
 let mut pc: u32 = 0x1116fcaa;
 loop { match pc {
 0x1116fcaa => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1116fcb7); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fcbb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fcbb); }
 let mut pc: u32 = 0x1116fcbb;
 loop { match pc {
 0x1116fcbb => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1116fcc8); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fccc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fccc); }
 let mut pc: u32 = 0x1116fccc;
 loop { match pc {
 0x1116fccc => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1116fcd9); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fcdd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fcdd); }
 let mut pc: u32 = 0x1116fcdd;
 loop { match pc {
 0x1116fcdd => {
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101dec0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fce5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fce5); }
 let mut pc: u32 = 0x1116fce5;
 loop { match pc {
 0x1116fce5 => {
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x202u32); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fcf3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fcf3); }
 let mut pc: u32 = 0x1116fcf3;
 loop { match pc {
 0x1116fcf3 => {
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x204u32); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fd01(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fd01); }
 let mut pc: u32 = 0x1116fd01;
 loop { match pc {
 0x1116fd01 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1116fd0e); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fd12(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fd12); }
 let mut pc: u32 = 0x1116fd12;
 loop { match pc {
 0x1116fd12 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1116fd1f); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fd23(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fd23); }
 let mut pc: u32 = 0x1116fd23;
 loop { match pc {
 0x1116fd23 => {
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101dec0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fd2b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fd2b); }
 let mut pc: u32 = 0x1116fd2b;
 loop { match pc {
 0x1116fd2b => {
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x202u32); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fd39(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fd39); }
 let mut pc: u32 = 0x1116fd39;
 loop { match pc {
 0x1116fd39 => {
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x204u32); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fd47(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fd47); }
 let mut pc: u32 = 0x1116fd47;
 loop { match pc {
 0x1116fd47 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1116fd54); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fd58(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fd58); }
 let mut pc: u32 = 0x1116fd58;
 loop { match pc {
 0x1116fd58 => {
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_110c5480(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fd60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fd60); }
 let mut pc: u32 = 0x1116fd60;
 loop { match pc {
 0x1116fd60 => {
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x1cau32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fd6e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fd6e); }
 let mut pc: u32 = 0x1116fd6e;
 loop { match pc {
 0x1116fd6e => {
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x1d6u32); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fd7c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fd7c); }
 let mut pc: u32 = 0x1116fd7c;
 loop { match pc {
 0x1116fd7c => {
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_110e2f60(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fd84(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fd84); }
 let mut pc: u32 = 0x1116fd84;
 loop { match pc {
 0x1101e750 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x1101e793; continue; }
  pc = 0x1101e761; continue;
 }
 0x1101e761 => {
  { cpu.sub32(cpu.r32(0x1acu32.wrapping_add(cpu.ecx)), cpu.ebx); }
  if cpu.zf { pc = 0x1101e793; continue; }
  pc = 0x1101e769; continue;
 }
 0x1101e769 => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x140u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x141u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x142u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = cpu.r16(0x13eu32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1101e7af; continue; }
  pc = 0x1101e788; continue;
 }
 0x1101e788 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v: u32 = 0x78u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  pc = 0x1101e7a3; continue;
 }
 0x1101e793 => {
  { let v: u16 = cpu.r16(0x13eu32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1101e7af; continue; }
  pc = 0x1101e79f; continue;
 }
 0x1101e79f => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x78u32); cpu.ecx = v; }
  pc = 0x1101e7a3; continue;
 }
 0x1101e7a3 => {
  cpu.push(0x1101e7a8); f_1100ecc0(cpu);
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x13eu32.wrapping_add(cpu.esi), v); }
  pc = 0x1101e7af; continue;
 }
 0x1101e7af => {
  { let v: u16 = cpu.r16(0x13eu32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1101e805; continue; }
  pc = 0x1101e7bb; continue;
 }
 0x1101e7bb => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x78u32); cpu.edx = v; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1101e7fe; continue; }
  pc = 0x1101e7c9; continue;
 }
 0x1101e7c9 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x1101e7fe; continue; }
  pc = 0x1101e7e5; continue;
 }
 0x1101e7e5 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x1101e7f2; continue; }
  pc = 0x1101e7eb; continue;
 }
 0x1101e7eb => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xc8u32.wrapping_add(cpu.edi), v); }
  pc = 0x1101e7f2; continue;
 }
 0x1101e7f2 => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.edx); cpu.ecx = v; }
  cpu.push(0x1101e7fe); f_11003d70(cpu);
  pc = 0x1101e7fe; continue;
 }
 0x1101e7fe => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x13eu32.wrapping_add(cpu.esi), v); }
  pc = 0x1101e805; continue;
 }
 0x1101e805 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.ebx); }
  if cpu.zf { pc = 0x1101e847; continue; }
  pc = 0x1101e80f; continue;
 }
 0x1101e80f => {
  { cpu.sub32(cpu.r32(0x1acu32.wrapping_add(cpu.edx)), cpu.ebx); }
  if cpu.zf { pc = 0x1101e847; continue; }
  pc = 0x1101e817; continue;
 }
 0x1101e817 => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x13au32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x13bu32.wrapping_add(cpu.esi), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x13cu32.wrapping_add(cpu.esi), v); }
  { let v: u16 = cpu.r16(0x138u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1101e897; continue; }
  pc = 0x1101e836; continue;
 }
 0x1101e836 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x78u32); cpu.ecx = v; }
  cpu.push(0x1101e845); f_1100ecc0(cpu);
  pc = 0x1101e890; continue;
 }
 0x1101e847 => {
  { let v: u16 = cpu.r16(0x138u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1101e897; continue; }
  pc = 0x1101e853; continue;
 }
 0x1101e853 => {
  { let v: u32 = cpu.edx.wrapping_add(0x78u32); cpu.edx = v; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1101e890; continue; }
  pc = 0x1101e85b; continue;
 }
 0x1101e85b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x1101e890; continue; }
  pc = 0x1101e877; continue;
 }
 0x1101e877 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x1101e884; continue; }
  pc = 0x1101e87d; continue;
 }
 0x1101e87d => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xc8u32.wrapping_add(cpu.edi), v); }
  pc = 0x1101e884; continue;
 }
 0x1101e884 => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.edx); cpu.ecx = v; }
  cpu.push(0x1101e890); f_11003d70(cpu);
  pc = 0x1101e890; continue;
 }
 0x1101e890 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x138u32.wrapping_add(cpu.esi), v); }
  pc = 0x1101e897; continue;
 }
 0x1101e897 => {
  { let v: u16 = cpu.r16(0x138u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1101e8ed; continue; }
  pc = 0x1101e8a3; continue;
 }
 0x1101e8a3 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x78u32); cpu.edx = v; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1101e8e6; continue; }
  pc = 0x1101e8b1; continue;
 }
 0x1101e8b1 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x1101e8e6; continue; }
  pc = 0x1101e8cd; continue;
 }
 0x1101e8cd => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x1101e8da; continue; }
  pc = 0x1101e8d3; continue;
 }
 0x1101e8d3 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xc8u32.wrapping_add(cpu.edi), v); }
  pc = 0x1101e8da; continue;
 }
 0x1101e8da => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.edx); cpu.ecx = v; }
  cpu.push(0x1101e8e6); f_11003d70(cpu);
  pc = 0x1101e8e6; continue;
 }
 0x1101e8e6 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x138u32.wrapping_add(cpu.esi), v); }
  pc = 0x1101e8ed; continue;
 }
 0x1101e8ed => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1116fd84 => {
  { let v: u32 = cpu.r32(0xffffffb0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  pc = 0x1101e750; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fd8c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fd8c); }
 let mut pc: u32 = 0x1116fd8c;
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
 0x1116fd8c => {
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x1eau32); cpu.ecx = v; }
  pc = 0x1101e9a0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fd9a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fd9a); }
 let mut pc: u32 = 0x1116fd9a;
 loop { match pc {
 0x1116fd9a => {
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1116fda7); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fdab(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fdab); }
 let mut pc: u32 = 0x1116fdab;
 loop { match pc {
 0x1116fdab => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x138u32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fdb9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fdb9); }
 let mut pc: u32 = 0x1116fdb9;
 loop { match pc {
 0x1116fdb9 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x13eu32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fdc7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fdc7); }
 let mut pc: u32 = 0x1116fdc7;
 loop { match pc {
 0x1116fdc7 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1116fdd4); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fdd8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fdd8); }
 let mut pc: u32 = 0x1116fdd8;
 loop { match pc {
 0x1116fdd8 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1116fde5); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fde9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fde9); }
 let mut pc: u32 = 0x1116fde9;
 loop { match pc {
 0x1116fde9 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1116fdf6); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fdfa(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fdfa); }
 let mut pc: u32 = 0x1116fdfa;
 loop { match pc {
 0x1116fdfa => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1116fe07); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fe0b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fe0b); }
 let mut pc: u32 = 0x1116fe0b;
 loop { match pc {
 0x1116fe0b => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1116fe18); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fe1c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fe1c); }
 let mut pc: u32 = 0x1116fe1c;
 loop { match pc {
 0x1116fe1c => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1116fe25); f_11162dd8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fe27(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fe27); }
 let mut pc: u32 = 0x1116fe27;
 loop { match pc {
 0x1116fe27 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1116fe34); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fe38(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fe38); }
 let mut pc: u32 = 0x1116fe38;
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
 0x1116fe38 => {
  { let v: u32 = 0x11178ad0u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fe50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fe50); }
 let mut pc: u32 = 0x1116fe50;
 loop { match pc {
 0x1116fe50 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fe58(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fe58); }
 let mut pc: u32 = 0x1116fe58;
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
 0x1116fe58 => {
  { let v: u32 = 0x11178dd8u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fe70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fe70); }
 let mut pc: u32 = 0x1116fe70;
 loop { match pc {
 0x1116fe70 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x3b4u32); cpu.ecx = v; }
  f_1101d7c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fe7e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fe7e); }
 let mut pc: u32 = 0x1116fe7e;
 loop { match pc {
 0x1116fe7e => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x3f0u32); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fe8c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fe8c); }
 let mut pc: u32 = 0x1116fe8c;
 loop { match pc {
 0x1116fe8c => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x3f2u32); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fe9a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fe9a); }
 let mut pc: u32 = 0x1116fe9a;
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
 0x1116fe9a => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x444u32); cpu.ecx = v; }
  pc = 0x1101d530; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fea8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fea8); }
 let mut pc: u32 = 0x1116fea8;
 loop { match pc {
 0x1116fea8 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x464u32); cpu.ecx = v; }
  f_11091730(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116feb6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116feb6); }
 let mut pc: u32 = 0x1116feb6;
 loop { match pc {
 0x1116feb6 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x49au32); cpu.ecx = v; }
  f_11092140(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fec4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fec4); }
 let mut pc: u32 = 0x1116fec4;
 loop { match pc {
 0x1116fec4 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x4c0u32); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fed2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fed2); }
 let mut pc: u32 = 0x1116fed2;
 loop { match pc {
 0x1116fed2 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116feda(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116feda); }
 let mut pc: u32 = 0x1116feda;
 loop { match pc {
 0x1116feda => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_11021970(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fee2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fee2); }
 let mut pc: u32 = 0x1116fee2;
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
 0x1116fee2 => {
  { let v: u32 = 0x11178e00u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fef0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fef0); }
 let mut pc: u32 = 0x1116fef0;
 loop { match pc {
 0x1116fef0 => {
  { let v: u32 = cpu.r32(0xffffffbcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_11021970(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fef8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fef8); }
 let mut pc: u32 = 0x1116fef8;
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
 0x1116fef8 => {
  { let v: u32 = 0x11178e68u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116ff10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116ff10); }
 let mut pc: u32 = 0x1116ff10;
 loop { match pc {
 0x1116ff10 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_110c5480(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116ff18(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116ff18); }
 let mut pc: u32 = 0x1116ff18;
 loop { match pc {
 0x1116ff18 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x1cau32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116ff26(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116ff26); }
 let mut pc: u32 = 0x1116ff26;
 loop { match pc {
 0x1116ff26 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x1d6u32); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116ff34(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116ff34); }
 let mut pc: u32 = 0x1116ff34;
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
 0x1116ff34 => {
  { let v: u32 = 0x11178e90u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116ff40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116ff40); }
 let mut pc: u32 = 0x1116ff40;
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
 0x1116ff40 => {
  { cpu.sub32(cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x1116ff58; continue; }
  pc = 0x1116ff4a; continue;
 }
 0x1116ff4a => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffc4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116ff5f; continue;
 }
 0x1116ff58 => {
  { let v: u32 = 0x0u32; cpu.w32(0xffffffc4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1116ff5f; continue;
 }
 0x1116ff5f => {
  { let v: u32 = cpu.r32(0xffffffc4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  pc = 0x1101e110; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116ff67(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116ff67); }
 let mut pc: u32 = 0x1116ff67;
 loop { match pc {
 0x1116ff67 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_11021970(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116ff6f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116ff6f); }
 let mut pc: u32 = 0x1116ff6f;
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
 0x1116ff6f => {
  { let v: u32 = 0x11178ec8u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116ff80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116ff80); }
 let mut pc: u32 = 0x1116ff80;
 loop { match pc {
 0x1116ff80 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x138u32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116ff8e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116ff8e); }
 let mut pc: u32 = 0x1116ff8e;
 loop { match pc {
 0x1116ff8e => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x13eu32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116ff9c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116ff9c); }
 let mut pc: u32 = 0x1116ff9c;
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
 0x1116ff9c => {
  { let v: u32 = 0x11178ef8u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116ffb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116ffb0); }
 let mut pc: u32 = 0x1116ffb0;
 loop { match pc {
 0x1116ffb0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x138u32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116ffbe(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116ffbe); }
 let mut pc: u32 = 0x1116ffbe;
 loop { match pc {
 0x1116ffbe => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x13eu32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116ffcc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116ffcc); }
 let mut pc: u32 = 0x1116ffcc;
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
 0x1116ffcc => {
  { let v: u32 = 0x11178f28u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116ffe0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116ffe0); }
 let mut pc: u32 = 0x1116ffe0;
 loop { match pc {
 0x1116ffe0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x138u32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116ffee(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116ffee); }
 let mut pc: u32 = 0x1116ffee;
 loop { match pc {
 0x1116ffee => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x13eu32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1116fffc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1116fffc); }
 let mut pc: u32 = 0x1116fffc;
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
 0x1116fffc => {
  { let v: u32 = 0x11178f58u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170010(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170010); }
 let mut pc: u32 = 0x11170010;
 loop { match pc {
 0x11170010 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x138u32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117001e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117001e); }
 let mut pc: u32 = 0x1117001e;
 loop { match pc {
 0x1117001e => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x13eu32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117002c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117002c); }
 let mut pc: u32 = 0x1117002c;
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
 0x1117002c => {
  { let v: u32 = 0x11178f88u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170040(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170040); }
 let mut pc: u32 = 0x11170040;
 loop { match pc {
 0x11170040 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1117004d); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170051(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170051); }
 let mut pc: u32 = 0x11170051;
 loop { match pc {
 0x11170051 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101dec0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170059(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170059); }
 let mut pc: u32 = 0x11170059;
 loop { match pc {
 0x11170059 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x1eu32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170064(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170064); }
 let mut pc: u32 = 0x11170064;
 loop { match pc {
 0x11170064 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x2au32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117006f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117006f); }
 let mut pc: u32 = 0x1117006f;
 loop { match pc {
 0x1117006f => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x36u32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117007a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117007a); }
 let mut pc: u32 = 0x1117007a;
 loop { match pc {
 0x1117007a => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x1eeu32); cpu.ecx = v; }
  f_1110a5e0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170088(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170088); }
 let mut pc: u32 = 0x11170088;
 loop { match pc {
 0x11170088 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x32cu32); cpu.ecx = v; }
  f_11012240(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170096(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170096); }
 let mut pc: u32 = 0x11170096;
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
 0x11170096 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x338u32); cpu.ecx = v; }
  pc = 0x1101d530; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111700a4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111700a4); }
 let mut pc: u32 = 0x111700a4;
 loop { match pc {
 0x111700a4 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x20u32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111700af(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111700af); }
 let mut pc: u32 = 0x111700af;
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
 0x111700af => {
  { let v: u32 = 0x11178fb8u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111700c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111700c0); }
 let mut pc: u32 = 0x111700c0;
 loop { match pc {
 0x111700c0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x111700cd); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111700d1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111700d1); }
 let mut pc: u32 = 0x111700d1;
 loop { match pc {
 0x111700d1 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_11114ce0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111700d9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111700d9); }
 let mut pc: u32 = 0x111700d9;
 loop { match pc {
 0x111700d9 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x38eu32); cpu.ecx = v; }
  f_1101d430(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111700e7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111700e7); }
 let mut pc: u32 = 0x111700e7;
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
 0x111700e7 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x3aau32); cpu.ecx = v; }
  pc = 0x11021ac0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111700f5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111700f5); }
 let mut pc: u32 = 0x111700f5;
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
 0x111700f5 => {
  { let v: u32 = 0x11179020u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170100(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170100); }
 let mut pc: u32 = 0x11170100;
 loop { match pc {
 0x11170100 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101dec0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170108(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170108); }
 let mut pc: u32 = 0x11170108;
 loop { match pc {
 0x11170108 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x1eu32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170113(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170113); }
 let mut pc: u32 = 0x11170113;
 loop { match pc {
 0x11170113 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x2au32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117011e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117011e); }
 let mut pc: u32 = 0x1117011e;
 loop { match pc {
 0x1117011e => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x36u32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170129(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170129); }
 let mut pc: u32 = 0x11170129;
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
 0x11170129 => {
  { let v: u32 = 0x11179060u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170140(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170140); }
 let mut pc: u32 = 0x11170140;
 loop { match pc {
 0x11170140 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1117014d); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170151(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170151); }
 let mut pc: u32 = 0x11170151;
 loop { match pc {
 0x11170151 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101dec0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170159(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170159); }
 let mut pc: u32 = 0x11170159;
 loop { match pc {
 0x11170159 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x1eeu32); cpu.ecx = v; }
  f_1110a5e0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170167(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170167); }
 let mut pc: u32 = 0x11170167;
 loop { match pc {
 0x11170167 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x32cu32); cpu.ecx = v; }
  f_11012240(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170175(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170175); }
 let mut pc: u32 = 0x11170175;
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
 0x11170175 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x338u32); cpu.ecx = v; }
  pc = 0x1101d530; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170183(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170183); }
 let mut pc: u32 = 0x11170183;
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
 0x11170183 => {
  { let v: u32 = 0x111790a0u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170190(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170190); }
 let mut pc: u32 = 0x11170190;
 loop { match pc {
 0x11170190 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1117019d); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111701a1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111701a1); }
 let mut pc: u32 = 0x111701a1;
 loop { match pc {
 0x111701a1 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101dec0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111701a9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111701a9); }
 let mut pc: u32 = 0x111701a9;
 loop { match pc {
 0x111701a9 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x1eeu32); cpu.ecx = v; }
  f_1110a5e0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111701b7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111701b7); }
 let mut pc: u32 = 0x111701b7;
 loop { match pc {
 0x111701b7 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_11114ce0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111701bf(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111701bf); }
 let mut pc: u32 = 0x111701bf;
 loop { match pc {
 0x111701bf => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x38eu32); cpu.ecx = v; }
  f_1101d430(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111701cd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111701cd); }
 let mut pc: u32 = 0x111701cd;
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
 0x111701cd => {
  { let v: u32 = 0x111790e8u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111701e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111701e0); }
 let mut pc: u32 = 0x111701e0;
 loop { match pc {
 0x111701e0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x111701ed); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111701f1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111701f1); }
 let mut pc: u32 = 0x111701f1;
 loop { match pc {
 0x111701f1 => {
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_11114ce0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111701f9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111701f9); }
 let mut pc: u32 = 0x111701f9;
 loop { match pc {
 0x111701f9 => {
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x38eu32); cpu.ecx = v; }
  f_1101d430(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170207(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170207); }
 let mut pc: u32 = 0x11170207;
 loop { match pc {
 0x11170207 => {
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x3a2u32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170215(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170215); }
 let mut pc: u32 = 0x11170215;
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
 0x11170215 => {
  { let v: u32 = 0x11179130u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170220(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170220); }
 let mut pc: u32 = 0x11170220;
 loop { match pc {
 0x11170220 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1117022d); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170231(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170231); }
 let mut pc: u32 = 0x11170231;
 loop { match pc {
 0x11170231 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101dec0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170239(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170239); }
 let mut pc: u32 = 0x11170239;
 loop { match pc {
 0x11170239 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x1eeu32); cpu.ecx = v; }
  f_1110a5e0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170247(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170247); }
 let mut pc: u32 = 0x11170247;
 loop { match pc {
 0x11170247 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_11114ce0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117024f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117024f); }
 let mut pc: u32 = 0x1117024f;
 loop { match pc {
 0x1117024f => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x38eu32); cpu.ecx = v; }
  f_1101d430(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117025d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117025d); }
 let mut pc: u32 = 0x1117025d;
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
 0x1117025d => {
  { let v: u32 = 0x11179170u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170270(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170270); }
 let mut pc: u32 = 0x11170270;
 loop { match pc {
 0x11170270 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1117027d); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170281(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170281); }
 let mut pc: u32 = 0x11170281;
 loop { match pc {
 0x11170281 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101dec0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170289(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170289); }
 let mut pc: u32 = 0x11170289;
 loop { match pc {
 0x11170289 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x1eeu32); cpu.ecx = v; }
  f_1110a5e0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170297(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170297); }
 let mut pc: u32 = 0x11170297;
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
 0x11170297 => {
  { let v: u32 = 0x111791b8u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111702b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111702b0); }
 let mut pc: u32 = 0x111702b0;
 loop { match pc {
 0x111702b0 => {
  { let v: u32 = 0xffffffacu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111702b8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111702b8); }
 let mut pc: u32 = 0x111702b8;
 loop { match pc {
 0x111702b8 => {
  { let v: u32 = 0xffffffb8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111702c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111702c0); }
 let mut pc: u32 = 0x111702c0;
 loop { match pc {
 0x111702c0 => {
  { let v: u32 = 0xffffffc4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111702c8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111702c8); }
 let mut pc: u32 = 0x111702c8;
 loop { match pc {
 0x111702c8 => {
  { let v: u32 = 0xffffffd0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111702d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111702d0); }
 let mut pc: u32 = 0x111702d0;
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
 0x111702d0 => {
  { let v: u32 = 0x111791f0u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111702e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111702e0); }
 let mut pc: u32 = 0x111702e0;
 loop { match pc {
 0x111702e0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x111702e9); f_11162dd8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111702eb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111702eb); }
 let mut pc: u32 = 0x111702eb;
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
 0x111702eb => {
  { let v: u32 = 0x11179230u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170300(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170300); }
 let mut pc: u32 = 0x11170300;
 loop { match pc {
 0x11170300 => {
  { let v: u32 = cpu.r32(0xfffffca4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x1u32; cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11170319; continue; }
  pc = 0x11170311; continue;
 }
 0x11170311 => {
  { let v: u32 = 0xffffffc0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1116e914(cpu); return;
 }
 0x11170319 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117031a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117031a); }
 let mut pc: u32 = 0x1117031a;
 loop { match pc {
 0x11025f00 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x214u32.wrapping_add(cpu.ecx); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x11025f0e); f_11025f20(cpu);
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x11025f15); f_1116e914(cpu);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1117031a => {
  { let v: u32 = 0xfffffdacu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x11025f00; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170325(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170325); }
 let mut pc: u32 = 0x11170325;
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
 0x11170325 => {
  { let v: u32 = 0x11179258u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170330(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170330); }
 let mut pc: u32 = 0x11170330;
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
 0x11170330 => {
  { let v: u32 = 0xfffffab4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x110149f0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117033b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117033b); }
 let mut pc: u32 = 0x1117033b;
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
 0x1117033b => {
  { let v: u32 = 0x11179288u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170350(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170350); }
 let mut pc: u32 = 0x11170350;
 loop { match pc {
 0x11170350 => {
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170358(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170358); }
 let mut pc: u32 = 0x11170358;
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
 0x11170358 => {
  { let v: u32 = 0x111792b0u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170370(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170370); }
 let mut pc: u32 = 0x11170370;
 loop { match pc {
 0x11170370 => {
  { let v: u32 = 0xffffffb4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d430(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170378(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170378); }
 let mut pc: u32 = 0x11170378;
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
 0x11170378 => {
  { let v: u32 = 0x111792d8u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170390(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170390); }
 let mut pc: u32 = 0x11170390;
 loop { match pc {
 0x1102aeb0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x111703dbu32; cpu.push(v); }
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
  if cpu.zf { pc = 0x1102af27; continue; }
  pc = 0x1102aedf; continue;
 }
 0x1102aedf => {
  { cpu.sub32(cpu.r32(0x1acu32.wrapping_add(cpu.edx)), cpu.ebx); }
  if cpu.zf { pc = 0x1102af27; continue; }
  pc = 0x1102aee7; continue;
 }
 0x1102aee7 => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x5u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x6u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1102af71; continue; }
  pc = 0x1102aefa; continue;
 }
 0x1102aefa => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = 0x78u32.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x1102af6d; continue; }
  pc = 0x1102af1f; continue;
 }
 0x1102af1f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x1102af61; continue; }
  pc = 0x1102af25; continue;
 }
 0x1102af25 => {
  pc = 0x1102af5a; continue;
 }
 0x1102af27 => {
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1102af71; continue; }
  pc = 0x1102af30; continue;
 }
 0x1102af30 => {
  { let v: u32 = cpu.edx.wrapping_add(0x78u32); cpu.edx = v; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1102af6d; continue; }
  pc = 0x1102af38; continue;
 }
 0x1102af38 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x1102af6d; continue; }
  pc = 0x1102af54; continue;
 }
 0x1102af54 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x1102af61; continue; }
  pc = 0x1102af5a; continue;
 }
 0x1102af5a => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xc8u32.wrapping_add(cpu.edi), v); }
  pc = 0x1102af61; continue;
 }
 0x1102af61 => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.edx); cpu.ecx = v; }
  cpu.push(0x1102af6d); f_11003d70(cpu);
  pc = 0x1102af6d; continue;
 }
 0x1102af6d => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x2u32.wrapping_add(cpu.esi), v); }
  pc = 0x1102af71; continue;
 }
 0x1102af71 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x1102afa7; continue; }
  pc = 0x1102af83; continue;
 }
 0x1102af83 => {
  { cpu.sub32(cpu.r32(0x1acu32.wrapping_add(cpu.ecx)), cpu.ebx); }
  if cpu.zf { pc = 0x1102afa7; continue; }
  pc = 0x1102af8b; continue;
 }
 0x1102af8b => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x5u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x6u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1102afbd; continue; }
  pc = 0x1102af9e; continue;
 }
 0x1102af9e => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x1102afb1; continue;
 }
 0x1102afa7 => {
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1102afbd; continue; }
  pc = 0x1102afb0; continue;
 }
 0x1102afb0 => {
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x1102afb1; continue;
 }
 0x1102afb1 => {
  { let v: u32 = cpu.ecx.wrapping_add(0x78u32); cpu.ecx = v; }
  cpu.push(0x1102afb9); f_1100ecc0(cpu);
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x2u32.wrapping_add(cpu.esi), v); }
  pc = 0x1102afbd; continue;
 }
 0x1102afbd => {
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1102b00d; continue; }
  pc = 0x1102afc6; continue;
 }
 0x1102afc6 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x78u32); cpu.edx = v; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1102b009; continue; }
  pc = 0x1102afd4; continue;
 }
 0x1102afd4 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x1102b009; continue; }
  pc = 0x1102aff0; continue;
 }
 0x1102aff0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x1102affd; continue; }
  pc = 0x1102aff6; continue;
 }
 0x1102aff6 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xc8u32.wrapping_add(cpu.edi), v); }
  pc = 0x1102affd; continue;
 }
 0x1102affd => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.edx); cpu.ecx = v; }
  cpu.push(0x1102b009); f_11003d70(cpu);
  pc = 0x1102b009; continue;
 }
 0x1102b009 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x2u32.wrapping_add(cpu.esi), v); }
  pc = 0x1102b00d; continue;
 }
 0x1102b00d => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11170390 => {
  { let v: u32 = 0xffffffb8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x1102aeb0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170398(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170398); }
 let mut pc: u32 = 0x11170398;
 loop { match pc {
 0x11170398 => {
  { let v: u32 = 0xffffffbau32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111703a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111703a0); }
 let mut pc: u32 = 0x111703a0;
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
 0x111703a0 => {
  { let v: u32 = 0x11179300u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111703b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111703b0); }
 let mut pc: u32 = 0x111703b0;
 loop { match pc {
 0x111703b0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x2u32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111703bb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111703bb); }
 let mut pc: u32 = 0x111703bb;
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
 0x111703bb => {
  { let v: u32 = 0x11179330u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111703d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111703d0); }
 let mut pc: u32 = 0x111703d0;
 loop { match pc {
 0x111703d0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x2u32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111703db(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111703db); }
 let mut pc: u32 = 0x111703db;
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
 0x111703db => {
  { let v: u32 = 0x11179358u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111703f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111703f0); }
 let mut pc: u32 = 0x111703f0;
 loop { match pc {
 0x111703f0 => {
  { let v: u32 = 0xffffffeeu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111703f8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111703f8); }
 let mut pc: u32 = 0x111703f8;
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
 0x111703f8 => {
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x1102bba0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170400(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170400); }
 let mut pc: u32 = 0x11170400;
 loop { match pc {
 0x11170400 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170408(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170408); }
 let mut pc: u32 = 0x11170408;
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
 0x11170408 => {
  { let v: u32 = 0x11179380u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170420(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170420); }
 let mut pc: u32 = 0x11170420;
 loop { match pc {
 0x11170420 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170428(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170428); }
 let mut pc: u32 = 0x11170428;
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
 0x11170428 => {
  { let v: u32 = 0x111793b8u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170440(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170440); }
 let mut pc: u32 = 0x11170440;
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
 0x11170440 => {
  { let v: u32 = 0xffffff30u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x1102d050; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117044b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117044b); }
 let mut pc: u32 = 0x1117044b;
 loop { match pc {
 0x1117044b => {
  { let v: u32 = 0xffffff32u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170456(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170456); }
 let mut pc: u32 = 0x11170456;
 loop { match pc {
 0x11170456 => {
  { let v: u32 = cpu.r32(0xffffff48u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170461(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170461); }
 let mut pc: u32 = 0x11170461;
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
 0x11170461 => {
  { let v: u32 = 0x111793e0u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170470(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170470); }
 let mut pc: u32 = 0x11170470;
 loop { match pc {
 0x11170470 => {
  { let v: u32 = 0xffffff70u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11012240(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117047b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117047b); }
 let mut pc: u32 = 0x1117047b;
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
 0x1117047b => {
  { let v: u32 = 0x11179418u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170490(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170490); }
 let mut pc: u32 = 0x11170490;
 loop { match pc {
 0x11170490 => {
  { let v: u32 = 0xffffff24u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117049b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117049b); }
 let mut pc: u32 = 0x1117049b;
 loop { match pc {
 0x1117049b => {
  { let v: u32 = 0xffffff2cu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111704a6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111704a6); }
 let mut pc: u32 = 0x111704a6;
 loop { match pc {
 0x111704a6 => {
  { let v: u32 = 0xffffff24u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034f60(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111704b1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111704b1); }
 let mut pc: u32 = 0x111704b1;
 loop { match pc {
 0x111704b1 => {
  { let v: u32 = 0xffffff24u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111704bc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111704bc); }
 let mut pc: u32 = 0x111704bc;
 loop { match pc {
 0x111704bc => {
  { let v: u32 = 0xffffff2cu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111704c7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111704c7); }
 let mut pc: u32 = 0x111704c7;
 loop { match pc {
 0x111704c7 => {
  { let v: u32 = cpu.r32(0xffffff20u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111704d2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111704d2); }
 let mut pc: u32 = 0x111704d2;
 loop { match pc {
 0x111704d2 => {
  { let v: u32 = 0xffffff26u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111704dd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111704dd); }
 let mut pc: u32 = 0x111704dd;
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
 0x111704dd => {
  { let v: u32 = 0x11179440u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111704f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111704f0); }
 let mut pc: u32 = 0x111704f0;
 loop { match pc {
 0x111704f0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x2u32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111704fb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111704fb); }
 let mut pc: u32 = 0x111704fb;
 loop { match pc {
 0x111704fb => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170503(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170503); }
 let mut pc: u32 = 0x11170503;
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
 0x11170503 => {
  { let v: u32 = 0x11179498u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170510(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170510); }
 let mut pc: u32 = 0x11170510;
 loop { match pc {
 0x11170510 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_11034de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170518(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170518); }
 let mut pc: u32 = 0x11170518;
 loop { match pc {
 0x11170518 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x8u32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170523(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170523); }
 let mut pc: u32 = 0x11170523;
 loop { match pc {
 0x11170523 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117052b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117052b); }
 let mut pc: u32 = 0x1117052b;
 loop { match pc {
 0x1117052b => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x2u32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170536(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170536); }
 let mut pc: u32 = 0x11170536;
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
 0x11170536 => {
  { let v: u32 = 0x111794c8u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170540(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170540); }
 let mut pc: u32 = 0x11170540;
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
 0x11170540 => {
  { let v: u32 = 0xfffffed0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x11035750; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117054b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117054b); }
 let mut pc: u32 = 0x1117054b;
 loop { match pc {
 0x1117054b => {
  { let v: u32 = 0xfffffed0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170556(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170556); }
 let mut pc: u32 = 0x11170556;
 loop { match pc {
 0x11170556 => {
  { let v: u32 = 0xfffffee6u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170561(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170561); }
 let mut pc: u32 = 0x11170561;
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
 0x11170561 => {
  { let v: u32 = 0x11179508u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170570(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170570); }
 let mut pc: u32 = 0x11170570;
 loop { match pc {
 0x11170570 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x2u32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117057b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117057b); }
 let mut pc: u32 = 0x1117057b;
 loop { match pc {
 0x1117057b => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_11034de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170583(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170583); }
 let mut pc: u32 = 0x11170583;
 loop { match pc {
 0x11170583 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x16u32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117058e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117058e); }
 let mut pc: u32 = 0x1117058e;
 loop { match pc {
 0x1117058e => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x1cu32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170599(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170599); }
 let mut pc: u32 = 0x11170599;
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
 0x11170599 => {
  { let v: u32 = 0x11179540u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111705b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111705b0); }
 let mut pc: u32 = 0x111705b0;
 loop { match pc {
 0x111705b0 => {
  { let v: u32 = 0xfffff600u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111705bb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111705bb); }
 let mut pc: u32 = 0x111705bb;
 loop { match pc {
 0x111705bb => {
  { let v: u32 = 0xfffff8acu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_111604b0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111705c6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111705c6); }
 let mut pc: u32 = 0x111705c6;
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
 0x111705c6 => {
  { let v: u32 = 0x11179580u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111705d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111705d0); }
 let mut pc: u32 = 0x111705d0;
 loop { match pc {
 0x111705d0 => {
  { let v: u32 = 0xffffff2au32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111705db(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111705db); }
 let mut pc: u32 = 0x111705db;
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
 0x111705db => {
  { let v: u32 = 0xffffff20u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x1102bba0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111705e6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111705e6); }
 let mut pc: u32 = 0x111705e6;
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
 0x111705e6 => {
  { let v: u32 = 0x111795b0u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111705f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111705f0); }
 let mut pc: u32 = 0x111705f0;
 loop { match pc {
 0x111705f0 => {
  { let v: u32 = 0xffffffb6u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111705f8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111705f8); }
 let mut pc: u32 = 0x111705f8;
 loop { match pc {
 0x111705f8 => {
  { let v: u32 = 0xffffffb4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170600(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170600); }
 let mut pc: u32 = 0x11170600;
 loop { match pc {
 0x11170600 => {
  { let v: u32 = 0xffffffbcu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170608(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170608); }
 let mut pc: u32 = 0x11170608;
 loop { match pc {
 0x11170608 => {
  { let v: u32 = 0xffffffb4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034f60(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170610(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170610); }
 let mut pc: u32 = 0x11170610;
 loop { match pc {
 0x11170610 => {
  { let v: u32 = 0xffffffb4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170618(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170618); }
 let mut pc: u32 = 0x11170618;
 loop { match pc {
 0x11170618 => {
  { let v: u32 = 0xffffffbcu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170620(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170620); }
 let mut pc: u32 = 0x11170620;
 loop { match pc {
 0x11170620 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170628(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170628); }
 let mut pc: u32 = 0x11170628;
 loop { match pc {
 0x11170628 => {
  { let v: u32 = 0xffffffb6u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170630(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170630); }
 let mut pc: u32 = 0x11170630;
 loop { match pc {
 0x11170630 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170638(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170638); }
 let mut pc: u32 = 0x11170638;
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
 0x11170638 => {
  { let v: u32 = 0x111795e0u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170650(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170650); }
 let mut pc: u32 = 0x11170650;
 loop { match pc {
 0x11170650 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x78u32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117065b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117065b); }
 let mut pc: u32 = 0x1117065b;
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
 0x1117065b => {
  { let v: u32 = 0x11179648u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170670(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170670); }
 let mut pc: u32 = 0x11170670;
 loop { match pc {
 0x11170670 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x20u32); cpu.ecx = v; }
  f_1103cac0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117067b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117067b); }
 let mut pc: u32 = 0x1117067b;
 loop { match pc {
 0x1117067b => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xb8u32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170689(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170689); }
 let mut pc: u32 = 0x11170689;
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
 0x11170689 => {
  { let v: u32 = 0x11179670u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111706a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111706a0); }
 let mut pc: u32 = 0x111706a0;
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
 0x111706a0 => {
  { let v: u32 = 0xffffff74u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x110422a0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111706ab(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111706ab); }
 let mut pc: u32 = 0x111706ab;
 loop { match pc {
 0x111706ab => {
  { let v: u32 = 0xffffff76u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111706b6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111706b6); }
 let mut pc: u32 = 0x111706b6;
 loop { match pc {
 0x111706b6 => {
  { let v: u32 = 0xffffff76u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111706c1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111706c1); }
 let mut pc: u32 = 0x111706c1;
 loop { match pc {
 0x111706c1 => {
  { let v: u32 = cpu.r32(0xffffff9cu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111706c9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111706c9); }
 let mut pc: u32 = 0x111706c9;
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
 0x111706c9 => {
  { let v: u32 = 0x111796a0u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111706e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111706e0); }
 let mut pc: u32 = 0x111706e0;
 loop { match pc {
 0x111706e0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x2u32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111706eb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111706eb); }
 let mut pc: u32 = 0x111706eb;
 loop { match pc {
 0x111706eb => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111706f3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111706f3); }
 let mut pc: u32 = 0x111706f3;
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
 0x111706f3 => {
  { let v: u32 = 0x111796e0u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170700(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170700); }
 let mut pc: u32 = 0x11170700;
 loop { match pc {
 0x11170700 => {
  { let v: u32 = 0xffffffb4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11012240(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170708(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170708); }
 let mut pc: u32 = 0x11170708;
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
 0x11170708 => {
  { let v: u32 = 0x11179710u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170720(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170720); }
 let mut pc: u32 = 0x11170720;
 loop { match pc {
 0x11170720 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170728(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170728); }
 let mut pc: u32 = 0x11170728;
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
 0x11170728 => {
  { let v: u32 = 0x11179738u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170740(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170740); }
 let mut pc: u32 = 0x11170740;
 loop { match pc {
 0x11170740 => {
  { let v: u32 = 0xfffffea4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11012240(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117074b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117074b); }
 let mut pc: u32 = 0x1117074b;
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
 0x1117074b => {
  { let v: u32 = 0xffffff00u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x1102bba0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170756(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170756); }
 let mut pc: u32 = 0x11170756;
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
 0x11170756 => {
  { let v: u32 = 0x11179760u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170760(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170760); }
 let mut pc: u32 = 0x11170760;
 loop { match pc {
 0x11170760 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xau32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117076b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117076b); }
 let mut pc: u32 = 0x1117076b;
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
 0x1117076b => {
  { let v: u32 = 0x11179790u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170780(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170780); }
 let mut pc: u32 = 0x11170780;
 loop { match pc {
 0x11170780 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x30u32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117078b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117078b); }
 let mut pc: u32 = 0x1117078b;
 loop { match pc {
 0x1117078b => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170793(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170793); }
 let mut pc: u32 = 0x11170793;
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
 0x11170793 => {
  { let v: u32 = 0x111797b8u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111707a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111707a0); }
 let mut pc: u32 = 0x111707a0;
 loop { match pc {
 0x111707a0 => {
  { let v: u32 = 0xffffffdau32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111707a8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111707a8); }
 let mut pc: u32 = 0x111707a8;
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
 0x111707a8 => {
  { let v: u32 = 0xffffffd8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x1102d050; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111707b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111707b0); }
 let mut pc: u32 = 0x111707b0;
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
 0x111707b0 => {
  { let v: u32 = 0x111797e8u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111707c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111707c0); }
 let mut pc: u32 = 0x111707c0;
 loop { match pc {
 0x111707c0 => {
  { let v: u32 = 0xffffff54u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11012240(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111707cb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111707cb); }
 let mut pc: u32 = 0x111707cb;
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
 0x111707cb => {
  { let v: u32 = 0x11179818u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111707e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111707e0); }
 let mut pc: u32 = 0x111707e0;
 loop { match pc {
 0x111707e0 => {
  { let v: u32 = 0xffffff9au32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111707e8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111707e8); }
 let mut pc: u32 = 0x111707e8;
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
 0x111707e8 => {
  { let v: u32 = 0xffffff90u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x1102bba0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111707f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111707f0); }
 let mut pc: u32 = 0x111707f0;
 loop { match pc {
 0x111707f0 => {
  { let v: u32 = cpu.r32(0xffffff64u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111707fb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111707fb); }
 let mut pc: u32 = 0x111707fb;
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
 0x111707fb => {
  { let v: u32 = 0x11179840u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170810(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170810); }
 let mut pc: u32 = 0x11170810;
 loop { match pc {
 0x11170810 => {
  { let v: u32 = 0xffffff26u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117081b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117081b); }
 let mut pc: u32 = 0x1117081b;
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
 0x1117081b => {
  { let v: u32 = 0xffffff24u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x1102d050; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170826(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170826); }
 let mut pc: u32 = 0x11170826;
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
 0x11170826 => {
  { let v: u32 = 0x11179878u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170830(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170830); }
 let mut pc: u32 = 0x11170830;
 loop { match pc {
 0x11170830 => {
  { let v: u32 = 0xffffff40u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11012240(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117083b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117083b); }
 let mut pc: u32 = 0x1117083b;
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
 0x1117083b => {
  { let v: u32 = 0x111798a8u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170850(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170850); }
 let mut pc: u32 = 0x11170850;
 loop { match pc {
 0x11170850 => {
  { let v: u32 = 0xffffffeeu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170858(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170858); }
 let mut pc: u32 = 0x11170858;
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
 0x11170858 => {
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x1102bba0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170860(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170860); }
 let mut pc: u32 = 0x11170860;
 loop { match pc {
 0x11170860 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170868(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170868); }
 let mut pc: u32 = 0x11170868;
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
 0x11170868 => {
  { let v: u32 = 0x111798d0u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170880(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170880); }
 let mut pc: u32 = 0x11170880;
 loop { match pc {
 0x11170880 => {
  { let v: u32 = 0xffffff24u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11012240(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117088b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117088b); }
 let mut pc: u32 = 0x1117088b;
 loop { match pc {
 0x1117088b => {
  { let v: u32 = 0xffffff48u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d430(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170896(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170896); }
 let mut pc: u32 = 0x11170896;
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
 0x11170896 => {
  { let v: u32 = 0x11179908u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111708a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111708a0); }
 let mut pc: u32 = 0x111708a0;
 loop { match pc {
 0x111708a0 => {
  { let v: u32 = 0xffffffc4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d430(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111708a8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111708a8); }
 let mut pc: u32 = 0x111708a8;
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
 0x111708a8 => {
  { let v: u32 = 0x11179938u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111708c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111708c0); }
 let mut pc: u32 = 0x111708c0;
 loop { match pc {
 0x111708c0 => {
  { let v: u32 = 0xffffffb0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d430(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111708c8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111708c8); }
 let mut pc: u32 = 0x111708c8;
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
 0x111708c8 => {
  { let v: u32 = 0x11179960u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111708e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111708e0); }
 let mut pc: u32 = 0x111708e0;
 loop { match pc {
 0x111708e0 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101d590(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111708e8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111708e8); }
 let mut pc: u32 = 0x111708e8;
 loop { match pc {
 0x111708e8 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x604u32); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111708f6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111708f6); }
 let mut pc: u32 = 0x111708f6;
 loop { match pc {
 0x111708f6 => {
  { let v = 0x1101d430u32; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  { let v = 0x1eu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0x606u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1117090d); f_11162c62(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117090e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117090e); }
 let mut pc: u32 = 0x1117090e;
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
 0x1117090e => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x686u32); cpu.ecx = v; }
  pc = 0x1101d920; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117091c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117091c); }
 let mut pc: u32 = 0x1117091c;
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
 0x1117091c => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x69eu32); cpu.ecx = v; }
  pc = 0x1101d530; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117092a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117092a); }
 let mut pc: u32 = 0x1117092a;
 loop { match pc {
 0x1117092a => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x6deu32); cpu.ecx = v; }
  f_11011e00(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170938(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170938); }
 let mut pc: u32 = 0x11170938;
 loop { match pc {
 0x11170938 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170940(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170940); }
 let mut pc: u32 = 0x11170940;
 loop { match pc {
 0x11170940 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x3b4u32); cpu.ecx = v; }
  f_1101d7c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117094e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117094e); }
 let mut pc: u32 = 0x1117094e;
 loop { match pc {
 0x1117094e => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x3f0u32); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117095c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117095c); }
 let mut pc: u32 = 0x1117095c;
 loop { match pc {
 0x1117095c => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x3f2u32); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117096a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117096a); }
 let mut pc: u32 = 0x1117096a;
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
 0x1117096a => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x444u32); cpu.ecx = v; }
  pc = 0x1101d530; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170978(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170978); }
 let mut pc: u32 = 0x11170978;
 loop { match pc {
 0x11170978 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x464u32); cpu.ecx = v; }
  f_11091730(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170986(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170986); }
 let mut pc: u32 = 0x11170986;
 loop { match pc {
 0x11170986 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x49au32); cpu.ecx = v; }
  f_11092140(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170994(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170994); }
 let mut pc: u32 = 0x11170994;
 loop { match pc {
 0x11170994 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x4c0u32); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111709a2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111709a2); }
 let mut pc: u32 = 0x111709a2;
 loop { match pc {
 0x111709a2 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111709aa(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111709aa); }
 let mut pc: u32 = 0x111709aa;
 loop { match pc {
 0x111709aa => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_11021970(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111709b2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111709b2); }
 let mut pc: u32 = 0x111709b2;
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
 0x111709b2 => {
  { let v: u32 = 0x11179988u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111709c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111709c0); }
 let mut pc: u32 = 0x111709c0;
 loop { match pc {
 0x111709c0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x111709d3); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111709d7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111709d7); }
 let mut pc: u32 = 0x111709d7;
 loop { match pc {
 0x111709d7 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x111709ea); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111709ee(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111709ee); }
 let mut pc: u32 = 0x111709ee;
 loop { match pc {
 0x111709ee => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101d590(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111709f6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111709f6); }
 let mut pc: u32 = 0x111709f6;
 loop { match pc {
 0x111709f6 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x604u32); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170a04(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170a04); }
 let mut pc: u32 = 0x11170a04;
 loop { match pc {
 0x11170a04 => {
  { let v = 0x1101d430u32; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  { let v = 0x1eu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0x606u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11170a1b); f_11162c62(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170a1c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170a1c); }
 let mut pc: u32 = 0x11170a1c;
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
 0x11170a1c => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x686u32); cpu.ecx = v; }
  pc = 0x1101d920; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
