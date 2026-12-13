#![allow(warnings)]
use recomp_runtime::Cpu;
use super::*;

pub fn f_11170a2a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170a2a); }
 let mut pc: u32 = 0x11170a2a;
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
 0x11170a2a => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x69eu32); cpu.ecx = v; }
  pc = 0x1101d530; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170a38(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170a38); }
 let mut pc: u32 = 0x11170a38;
 loop { match pc {
 0x11170a38 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x6deu32); cpu.ecx = v; }
  f_11011e00(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170a46(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170a46); }
 let mut pc: u32 = 0x11170a46;
 loop { match pc {
 0x11170a46 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x71au32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170a54(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170a54); }
 let mut pc: u32 = 0x11170a54;
 loop { match pc {
 0x11170a54 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x7c0u32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170a62(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170a62); }
 let mut pc: u32 = 0x11170a62;
 loop { match pc {
 0x11170a62 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11170a75); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170a79(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170a79); }
 let mut pc: u32 = 0x11170a79;
 loop { match pc {
 0x11170a79 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101d590(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170a81(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170a81); }
 let mut pc: u32 = 0x11170a81;
 loop { match pc {
 0x11170a81 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x604u32); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170a8f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170a8f); }
 let mut pc: u32 = 0x11170a8f;
 loop { match pc {
 0x11170a8f => {
  { let v = 0x1101d430u32; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  { let v = 0x1eu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0x606u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11170aa6); f_11162c62(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170aa7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170aa7); }
 let mut pc: u32 = 0x11170aa7;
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
 0x11170aa7 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x686u32); cpu.ecx = v; }
  pc = 0x1101d920; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170ab5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170ab5); }
 let mut pc: u32 = 0x11170ab5;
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
 0x11170ab5 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x69eu32); cpu.ecx = v; }
  pc = 0x1101d530; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170ac3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170ac3); }
 let mut pc: u32 = 0x11170ac3;
 loop { match pc {
 0x11170ac3 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x6deu32); cpu.ecx = v; }
  f_11011e00(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170ad1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170ad1); }
 let mut pc: u32 = 0x11170ad1;
 loop { match pc {
 0x11170ad1 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x71au32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170adf(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170adf); }
 let mut pc: u32 = 0x11170adf;
 loop { match pc {
 0x11170adf => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x7c0u32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170aed(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170aed); }
 let mut pc: u32 = 0x11170aed;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11170aed => {
  { let v: u32 = 0x11179a28u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170b00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170b00); }
 let mut pc: u32 = 0x11170b00;
 loop { match pc {
 0x11170b00 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x3b4u32); cpu.ecx = v; }
  f_1101d7c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170b0e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170b0e); }
 let mut pc: u32 = 0x11170b0e;
 loop { match pc {
 0x11170b0e => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x3f0u32); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170b1c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170b1c); }
 let mut pc: u32 = 0x11170b1c;
 loop { match pc {
 0x11170b1c => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x3f2u32); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170b2a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170b2a); }
 let mut pc: u32 = 0x11170b2a;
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
 0x11170b2a => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x444u32); cpu.ecx = v; }
  pc = 0x1101d530; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170b38(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170b38); }
 let mut pc: u32 = 0x11170b38;
 loop { match pc {
 0x11170b38 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x464u32); cpu.ecx = v; }
  f_11091730(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170b46(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170b46); }
 let mut pc: u32 = 0x11170b46;
 loop { match pc {
 0x11170b46 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101d590(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170b4e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170b4e); }
 let mut pc: u32 = 0x11170b4e;
 loop { match pc {
 0x11170b4e => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x604u32); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170b5c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170b5c); }
 let mut pc: u32 = 0x11170b5c;
 loop { match pc {
 0x11170b5c => {
  { let v = 0x1101d430u32; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  { let v = 0x1eu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0x606u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11170b73); f_11162c62(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170b74(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170b74); }
 let mut pc: u32 = 0x11170b74;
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
 0x11170b74 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x686u32); cpu.ecx = v; }
  pc = 0x1101d920; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170b82(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170b82); }
 let mut pc: u32 = 0x11170b82;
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
 0x11170b82 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x69eu32); cpu.ecx = v; }
  pc = 0x1101d530; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170b90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170b90); }
 let mut pc: u32 = 0x11170b90;
 loop { match pc {
 0x11170b90 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x4u32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170b9b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170b9b); }
 let mut pc: u32 = 0x11170b9b;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11170b9b => {
  { let v: u32 = 0x11179ae0u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170bb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170bb0); }
 let mut pc: u32 = 0x11170bb0;
 loop { match pc {
 0x11170bb0 => {
  { let v: u32 = 0xffffff50u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11056090(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170bbb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170bbb); }
 let mut pc: u32 = 0x11170bbb;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11170bbb => {
  { let v: u32 = 0x11179b58u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170bd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170bd0); }
 let mut pc: u32 = 0x11170bd0;
 loop { match pc {
 0x11170bd0 => {
  { let v: u32 = 0xffffff60u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11056090(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170bdb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170bdb); }
 let mut pc: u32 = 0x11170bdb;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11170bdb => {
  { let v: u32 = 0x11179b80u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170bf0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170bf0); }
 let mut pc: u32 = 0x11170bf0;
 loop { match pc {
 0x11170bf0 => {
  { let v: u32 = 0xffffff64u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1115cbb0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170bfb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170bfb); }
 let mut pc: u32 = 0x11170bfb;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11170bfb => {
  { let v: u32 = 0x11179ba8u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170c10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170c10); }
 let mut pc: u32 = 0x11170c10;
 loop { match pc {
 0x11170c10 => {
  { let v: u32 = 0xffffff64u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11012240(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170c1b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170c1b); }
 let mut pc: u32 = 0x11170c1b;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11170c1b => {
  { let v: u32 = 0x11179bd0u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170c30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170c30); }
 let mut pc: u32 = 0x11170c30;
 loop { match pc {
 0x11170c30 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1115cbb0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170c38(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170c38); }
 let mut pc: u32 = 0x11170c38;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11170c38 => {
  { let v: u32 = 0x11179bf8u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170c50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170c50); }
 let mut pc: u32 = 0x11170c50;
 loop { match pc {
 0x11170c50 => {
  { let v: u32 = 0xffffff28u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170c5b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170c5b); }
 let mut pc: u32 = 0x11170c5b;
 loop { match pc {
 0x11170c5b => {
  { let v: u32 = 0xffffff24u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11011e00(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170c66(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170c66); }
 let mut pc: u32 = 0x11170c66;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11170c66 => {
  { let v: u32 = 0x11179c20u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170c70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170c70); }
 let mut pc: u32 = 0x11170c70;
 loop { match pc {
 0x11170c70 => {
  { let v: u32 = 0xffffffeeu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170c78(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170c78); }
 let mut pc: u32 = 0x11170c78;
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
 0x11170c78 => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x1105b1a0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170c80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170c80); }
 let mut pc: u32 = 0x11170c80;
 loop { match pc {
 0x11170c80 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170c88(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170c88); }
 let mut pc: u32 = 0x11170c88;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11170c88 => {
  { let v: u32 = 0x11179c50u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170ca0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170ca0); }
 let mut pc: u32 = 0x11170ca0;
 loop { match pc {
 0x11170ca0 => {
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1115cbb0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170ca8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170ca8); }
 let mut pc: u32 = 0x11170ca8;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11170ca8 => {
  { let v: u32 = 0x11179c88u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170cc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170cc0); }
 let mut pc: u32 = 0x11170cc0;
 loop { match pc {
 0x11170cc0 => {
  { let v: u32 = 0xffffffa8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11012240(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170cc8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170cc8); }
 let mut pc: u32 = 0x11170cc8;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11170cc8 => {
  { let v: u32 = 0x11179cb0u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170ce0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170ce0); }
 let mut pc: u32 = 0x11170ce0;
 loop { match pc {
 0x110684e0 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), 0x0u32); }
  if !cpu.zf { pc = 0x110684fb; continue; }
  pc = 0x110684e5; continue;
 }
 0x110684e5 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x194u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  let t = cpu.r32(0x20u32.wrapping_add(cpu.edx)); cpu.push(0x110684fb); cpu.call(t);
  pc = 0x110684fb; continue;
 }
 0x110684fb => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11170ce0 => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x110684e0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170ce8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170ce8); }
 let mut pc: u32 = 0x11170ce8;
 loop { match pc {
 0x11170ce8 => {
  { let v: u32 = 0xffffffd8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1115cbb0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170cf0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170cf0); }
 let mut pc: u32 = 0x11170cf0;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11170cf0 => {
  { let v: u32 = 0x11179cd8u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170d00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170d00); }
 let mut pc: u32 = 0x11170d00;
 loop { match pc {
 0x11170d00 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11170d13); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170d17(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170d17); }
 let mut pc: u32 = 0x11170d17;
 loop { match pc {
 0x11170d17 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101d590(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170d1f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170d1f); }
 let mut pc: u32 = 0x11170d1f;
 loop { match pc {
 0x11170d1f => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xab2u32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170d2d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170d2d); }
 let mut pc: u32 = 0x11170d2d;
 loop { match pc {
 0x11170d2d => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xabeu32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170d3b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170d3b); }
 let mut pc: u32 = 0x11170d3b;
 loop { match pc {
 0x11170d3b => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xacau32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170d49(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170d49); }
 let mut pc: u32 = 0x11170d49;
 loop { match pc {
 0x11170d49 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xad6u32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170d57(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170d57); }
 let mut pc: u32 = 0x11170d57;
 loop { match pc {
 0x11170d57 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xae2u32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170d65(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170d65); }
 let mut pc: u32 = 0x11170d65;
 loop { match pc {
 0x11170d65 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xaeeu32); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170d73(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170d73); }
 let mut pc: u32 = 0x11170d73;
 loop { match pc {
 0x11170d73 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xaf0u32); cpu.ecx = v; }
  f_1101d430(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170d81(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170d81); }
 let mut pc: u32 = 0x11170d81;
 loop { match pc {
 0x11170d81 => {
  { let v = 0x1101d430u32; cpu.push(v); }
  { let v = 0x5u32; cpu.push(v); }
  { let v = 0x1eu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0xb0eu32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11170d98); f_11162c62(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170d99(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170d99); }
 let mut pc: u32 = 0x11170d99;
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
 0x11170d99 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0xba4u32); cpu.ecx = v; }
  pc = 0x1101dce0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170da7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170da7); }
 let mut pc: u32 = 0x11170da7;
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
 0x11170da7 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0xbc8u32); cpu.ecx = v; }
  pc = 0x1101dce0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170db5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170db5); }
 let mut pc: u32 = 0x11170db5;
 loop { match pc {
 0x11170db5 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101d590(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170dbd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170dbd); }
 let mut pc: u32 = 0x11170dbd;
 loop { match pc {
 0x11170dbd => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xab2u32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170dcb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170dcb); }
 let mut pc: u32 = 0x11170dcb;
 loop { match pc {
 0x11170dcb => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xabeu32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170dd9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170dd9); }
 let mut pc: u32 = 0x11170dd9;
 loop { match pc {
 0x11170dd9 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xacau32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170de7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170de7); }
 let mut pc: u32 = 0x11170de7;
 loop { match pc {
 0x11170de7 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xad6u32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170df5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170df5); }
 let mut pc: u32 = 0x11170df5;
 loop { match pc {
 0x11170df5 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xae2u32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170e03(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170e03); }
 let mut pc: u32 = 0x11170e03;
 loop { match pc {
 0x11170e03 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xaeeu32); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170e11(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170e11); }
 let mut pc: u32 = 0x11170e11;
 loop { match pc {
 0x11170e11 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xaf0u32); cpu.ecx = v; }
  f_1101d430(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170e1f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170e1f); }
 let mut pc: u32 = 0x11170e1f;
 loop { match pc {
 0x11170e1f => {
  { let v = 0x1101d430u32; cpu.push(v); }
  { let v = 0x5u32; cpu.push(v); }
  { let v = 0x1eu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0xb0eu32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11170e36); f_11162c62(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170e37(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170e37); }
 let mut pc: u32 = 0x11170e37;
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
 0x11170e37 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0xba4u32); cpu.ecx = v; }
  pc = 0x1101dce0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170e45(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170e45); }
 let mut pc: u32 = 0x11170e45;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11170e45 => {
  { let v: u32 = 0x11179d08u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170e50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170e50); }
 let mut pc: u32 = 0x11170e50;
 loop { match pc {
 0x11170e50 => {
  { let v: u32 = 0xffffff98u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1106ef20(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170e58(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170e58); }
 let mut pc: u32 = 0x11170e58;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11170e58 => {
  { let v: u32 = 0x11179dd8u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170e70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170e70); }
 let mut pc: u32 = 0x11170e70;
 loop { match pc {
 0x11170e70 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1115cbb0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170e78(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170e78); }
 let mut pc: u32 = 0x11170e78;
 loop { match pc {
 0x11170e78 => {
  { let v: u32 = 0xffffffeeu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170e80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170e80); }
 let mut pc: u32 = 0x11170e80;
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
 0x11170e80 => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x1105b1a0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170e88(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170e88); }
 let mut pc: u32 = 0x11170e88;
 loop { match pc {
 0x11170e88 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170e90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170e90); }
 let mut pc: u32 = 0x11170e90;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11170e90 => {
  { let v: u32 = 0x11179e00u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170ea0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170ea0); }
 let mut pc: u32 = 0x11170ea0;
 loop { match pc {
 0x11170ea0 => {
  { let v: u32 = 0xffffff96u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170ea8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170ea8); }
 let mut pc: u32 = 0x11170ea8;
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
 0x11170ea8 => {
  { let v: u32 = 0xffffff94u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x110c58e0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170eb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170eb0); }
 let mut pc: u32 = 0x11170eb0;
 loop { match pc {
 0x11170eb0 => {
  { let v: u32 = cpu.r32(0xffffff9cu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170eb8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170eb8); }
 let mut pc: u32 = 0x11170eb8;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11170eb8 => {
  { let v: u32 = 0x11179e40u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170ed0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170ed0); }
 let mut pc: u32 = 0x11170ed0;
 loop { match pc {
 0x11170ed0 => {
  { let v: u32 = 0xffffff68u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1115cbb0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170edb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170edb); }
 let mut pc: u32 = 0x11170edb;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11170edb => {
  { let v: u32 = 0x11179e78u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170ef0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170ef0); }
 let mut pc: u32 = 0x11170ef0;
 loop { match pc {
 0x110684e0 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), 0x0u32); }
  if !cpu.zf { pc = 0x110684fb; continue; }
  pc = 0x110684e5; continue;
 }
 0x110684e5 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x194u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  let t = cpu.r32(0x20u32.wrapping_add(cpu.edx)); cpu.push(0x110684fb); cpu.call(t);
  pc = 0x110684fb; continue;
 }
 0x110684fb => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11170ef0 => {
  { let v: u32 = 0xffffff58u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x110684e0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170efb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170efb); }
 let mut pc: u32 = 0x11170efb;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11170efb => {
  { let v: u32 = 0x11179ea0u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170f10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170f10); }
 let mut pc: u32 = 0x11170f10;
 loop { match pc {
 0x11170f10 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11170f19); f_11162dd8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170f1b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170f1b); }
 let mut pc: u32 = 0x11170f1b;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11170f1b => {
  { let v: u32 = 0x11179ec8u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170f30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170f30); }
 let mut pc: u32 = 0x11170f30;
 loop { match pc {
 0x11170f30 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xcu32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170f3b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170f3b); }
 let mut pc: u32 = 0x11170f3b;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11170f3b => {
  { let v: u32 = 0x11179ef0u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170f50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170f50); }
 let mut pc: u32 = 0x11170f50;
 loop { match pc {
 0x11170f50 => {
  { let v: u32 = 0xffffffeeu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170f58(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170f58); }
 let mut pc: u32 = 0x11170f58;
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
 0x11170f58 => {
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x1102bba0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170f60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170f60); }
 let mut pc: u32 = 0x11170f60;
 loop { match pc {
 0x11170f60 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170f68(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170f68); }
 let mut pc: u32 = 0x11170f68;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11170f68 => {
  { let v: u32 = 0x11179f18u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170f80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170f80); }
 let mut pc: u32 = 0x11170f80;
 loop { match pc {
 0x11170f80 => {
  { let v: u32 = 0xffffffdcu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11012240(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170f88(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170f88); }
 let mut pc: u32 = 0x11170f88;
 loop { match pc {
 0x11170f88 => {
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170f90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170f90); }
 let mut pc: u32 = 0x11170f90;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11170f90 => {
  { let v: u32 = 0x11179f50u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170fa0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170fa0); }
 let mut pc: u32 = 0x11170fa0;
 loop { match pc {
 0x11092330 => {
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
  if cpu.zf { pc = 0x1109238f; continue; }
  pc = 0x11092347; continue;
 }
 0x11092347 => {
  { cpu.sub32(cpu.r32(0x1acu32.wrapping_add(cpu.edx)), cpu.ebx); }
  if cpu.zf { pc = 0x1109238f; continue; }
  pc = 0x1109234f; continue;
 }
 0x1109234f => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0xau32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0xbu32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = cpu.r16(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110923d9; continue; }
  pc = 0x11092362; continue;
 }
 0x11092362 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = 0x78u32.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x110923d5; continue; }
  pc = 0x11092387; continue;
 }
 0x11092387 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x110923c9; continue; }
  pc = 0x1109238d; continue;
 }
 0x1109238d => {
  pc = 0x110923c2; continue;
 }
 0x1109238f => {
  { let v: u16 = cpu.r16(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110923d9; continue; }
  pc = 0x11092398; continue;
 }
 0x11092398 => {
  { let v: u32 = cpu.edx.wrapping_add(0x78u32); cpu.edx = v; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110923d5; continue; }
  pc = 0x110923a0; continue;
 }
 0x110923a0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x110923d5; continue; }
  pc = 0x110923bc; continue;
 }
 0x110923bc => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x110923c9; continue; }
  pc = 0x110923c2; continue;
 }
 0x110923c2 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xc8u32.wrapping_add(cpu.esi), v); }
  pc = 0x110923c9; continue;
 }
 0x110923c9 => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.edx); cpu.ecx = v; }
  cpu.push(0x110923d5); f_11003d70(cpu);
  pc = 0x110923d5; continue;
 }
 0x110923d5 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x110923d9; continue;
 }
 0x110923d9 => {
  { let v: u16 = cpu.r16(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = (cpu.edi & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.edi as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1109248e; continue; }
  pc = 0x110923e6; continue;
 }
 0x110923e6 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v: u32 = cpu.edi & 0xffffu32; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = 0x78u32.wrapping_add(cpu.ecx); cpu.esi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edi.wrapping_mul(2)); cpu.edx = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(2))), (cpu.ebx as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x1109248a; continue; }
  pc = 0x1109240b; continue;
 }
 0x1109240b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x11092418; continue; }
  pc = 0x11092411; continue;
 }
 0x11092411 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xc8u32.wrapping_add(cpu.ecx), v); }
  pc = 0x11092418; continue;
 }
 0x11092418 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.esi)), cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x11092478; continue; }
  pc = 0x11092422; continue;
 }
 0x11092422 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x10u32); cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  if cpu.zf { pc = 0x11092464; continue; }
  pc = 0x1109242f; continue;
 }
 0x1109242f => {
  { let v: u32 = cpu.r32(0x11175030u32); cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.ebp; cpu.push(0x11092438); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x1117505cu32); cpu.push(0x1109243f); cpu.call(t);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 1u32); cpu.ecx = v; }
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.ebp; cpu.push(0x1109244d); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175060u32); cpu.push(0x11092454); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175058u32); cpu.push(0x1109245b); cpu.call(t);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x11092478; continue;
 }
 0x11092464 => {
  { let v: u32 = cpu.add32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x111750b0u32); cpu.push(0x1109246e); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175058u32); cpu.push(0x11092475); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x11092478; continue;
 }
 0x11092478 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u16 = (cpu.edi as u16); cpu.w16(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(2)), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esi), v); }
  pc = 0x1109248a; continue;
 }
 0x1109248a => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1109248e; continue;
 }
 0x1109248e => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11170fa0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  pc = 0x11092330; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170fa8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170fa8); }
 let mut pc: u32 = 0x11170fa8;
 loop { match pc {
 0x11170fa8 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170fb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170fb0); }
 let mut pc: u32 = 0x11170fb0;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11170fb0 => {
  { let v: u32 = 0x11179f80u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170fc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170fc0); }
 let mut pc: u32 = 0x11170fc0;
 loop { match pc {
 0x11170fc0 => {
  { let v: u32 = cpu.r32(0xffffff64u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x14u32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170fce(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170fce); }
 let mut pc: u32 = 0x11170fce;
 loop { match pc {
 0x11170fce => {
  { let v: u32 = cpu.r32(0xffffff64u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170fd9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170fd9); }
 let mut pc: u32 = 0x11170fd9;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11170fd9 => {
  { let v: u32 = 0x11179fb0u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170ff0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170ff0); }
 let mut pc: u32 = 0x11170ff0;
 loop { match pc {
 0x11170ff0 => {
  { let v: u32 = 0xfffffe38u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11012240(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11170ffb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11170ffb); }
 let mut pc: u32 = 0x11170ffb;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11170ffb => {
  { let v: u32 = 0x11179fe0u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171010(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171010); }
 let mut pc: u32 = 0x11171010;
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
 0x11171010 => {
  { let v: u32 = 0xffffff6cu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x1102d050; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117101b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117101b); }
 let mut pc: u32 = 0x1117101b;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1117101b => {
  { let v: u32 = 0x1117a008u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171030(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171030); }
 let mut pc: u32 = 0x11171030;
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
 0x11171030 => {
  { let v: u32 = 0xfffffdd8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x1102d050; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117103b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117103b); }
 let mut pc: u32 = 0x1117103b;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1117103b => {
  { let v: u32 = 0x1117a030u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171050(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171050); }
 let mut pc: u32 = 0x11171050;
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
 0x11171050 => {
  { let v: u32 = 0xffffff1cu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x1102d050; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117105b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117105b); }
 let mut pc: u32 = 0x1117105b;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1117105b => {
  { let v: u32 = 0x1117a058u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171070(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171070); }
 let mut pc: u32 = 0x11171070;
 loop { match pc {
 0x11171070 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x40u32); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117107b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117107b); }
 let mut pc: u32 = 0x1117107b;
 loop { match pc {
 0x1117107b => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x4eu32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171086(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171086); }
 let mut pc: u32 = 0x11171086;
 loop { match pc {
 0x11171086 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x5au32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171091(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171091); }
 let mut pc: u32 = 0x11171091;
 loop { match pc {
 0x11171091 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x66u32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117109c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117109c); }
 let mut pc: u32 = 0x1117109c;
 loop { match pc {
 0x1117109c => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x72u32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111710a7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111710a7); }
 let mut pc: u32 = 0x111710a7;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x111710a7 => {
  { let v: u32 = 0x1117a080u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111710c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111710c0); }
 let mut pc: u32 = 0x111710c0;
 loop { match pc {
 0x111710c0 => {
  { let v: u32 = 0xfffffe44u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11012240(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111710cb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111710cb); }
 let mut pc: u32 = 0x111710cb;
 loop { match pc {
 0x111710cb => {
  { let v: u32 = 0xfffffe32u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111710d6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111710d6); }
 let mut pc: u32 = 0x111710d6;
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
 0x111710d6 => {
  { let v: u32 = 0xfffffe28u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x1102bba0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111710e1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111710e1); }
 let mut pc: u32 = 0x111710e1;
 loop { match pc {
 0x111710e1 => {
  { let v: u32 = cpu.r32(0xfffffe6cu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x4u32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111710ef(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111710ef); }
 let mut pc: u32 = 0x111710ef;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x111710ef => {
  { let v: u32 = 0x1117a0c8u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171100(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171100); }
 let mut pc: u32 = 0x11171100;
 loop { match pc {
 0x11171100 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x8u32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117110b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117110b); }
 let mut pc: u32 = 0x1117110b;
 loop { match pc {
 0x1117110b => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xeu32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171116(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171116); }
 let mut pc: u32 = 0x11171116;
 loop { match pc {
 0x11171116 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x14u32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171121(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171121); }
 let mut pc: u32 = 0x11171121;
 loop { match pc {
 0x11171121 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x1au32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117112c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117112c); }
 let mut pc: u32 = 0x1117112c;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1117112c => {
  { let v: u32 = 0x1117a108u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171140(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171140); }
 let mut pc: u32 = 0x11171140;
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
 0x11171140 => {
  { let v: u32 = 0xffffff54u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x11035750; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117114b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117114b); }
 let mut pc: u32 = 0x1117114b;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1117114b => {
  { let v: u32 = 0x1117a148u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171160(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171160); }
 let mut pc: u32 = 0x11171160;
 loop { match pc {
 0x11171160 => {
  { let v: u32 = cpu.r32(0xffffff1cu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffff9cu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11171170); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171174(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171174); }
 let mut pc: u32 = 0x11171174;
 loop { match pc {
 0x11171174 => {
  { let v: u32 = cpu.r32(0xffffff9cu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x8u32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117117f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117117f); }
 let mut pc: u32 = 0x1117117f;
 loop { match pc {
 0x1117117f => {
  { let v: u32 = cpu.r32(0xffffff9cu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xeu32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117118a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117118a); }
 let mut pc: u32 = 0x1117118a;
 loop { match pc {
 0x1117118a => {
  { let v: u32 = cpu.r32(0xffffff9cu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x14u32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171195(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171195); }
 let mut pc: u32 = 0x11171195;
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
 0x11171195 => {
  { let v: u32 = 0xffffff68u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x11035750; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111711a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111711a0); }
 let mut pc: u32 = 0x111711a0;
 loop { match pc {
 0x111711a0 => {
  { let v: u32 = 0xffffff0cu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111711ab(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111711ab); }
 let mut pc: u32 = 0x111711ab;
 loop { match pc {
 0x111711ab => {
  { let v: u32 = 0xffffff14u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111711b6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111711b6); }
 let mut pc: u32 = 0x111711b6;
 loop { match pc {
 0x111711b6 => {
  { let v: u32 = 0xffffff0cu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034f60(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111711c1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111711c1); }
 let mut pc: u32 = 0x111711c1;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x111711c1 => {
  { let v: u32 = 0x1117a170u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111711d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111711d0); }
 let mut pc: u32 = 0x111711d0;
 loop { match pc {
 0x111711d0 => {
  { let v: u32 = 0xffffffeeu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111711d8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111711d8); }
 let mut pc: u32 = 0x111711d8;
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
 0x111711d8 => {
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x1102bba0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111711e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111711e0); }
 let mut pc: u32 = 0x111711e0;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x111711e0 => {
  { let v: u32 = 0x1117a1d0u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111711f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111711f0); }
 let mut pc: u32 = 0x111711f0;
 loop { match pc {
 0x111711f0 => {
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11012240(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111711f8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111711f8); }
 let mut pc: u32 = 0x111711f8;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x111711f8 => {
  { let v: u32 = 0x1117a200u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171210(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171210); }
 let mut pc: u32 = 0x11171210;
 loop { match pc {
 0x110a09b0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ebx)), cpu.ebp); }
  if cpu.zf { pc = 0x110a0acc; continue; }
  pc = 0x110a09c1; continue;
 }
 0x110a09c1 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110a0a9f; continue; }
  pc = 0x110a09d3; continue;
 }
 0x110a09d3 => {
  { let v = cpu.edi; cpu.push(v); }
  pc = 0x110a09d4; continue;
 }
 0x110a09d4 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(2)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebp as u16)); }
  if cpu.zf { pc = 0x110a0a8e; continue; }
  pc = 0x110a09e9; continue;
 }
 0x110a09e9 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.edi & 0xffffu32; cpu.edi = v; }
  { let v: u32 = 0x78u32.wrapping_add(cpu.edx); cpu.esi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edi.wrapping_mul(2)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(2))), (cpu.ebp as u16)); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x110a0a87; continue; }
  pc = 0x110a0a0f; continue;
 }
 0x110a0a0f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebp); }
  if cpu.zf { pc = 0x110a0a1c; continue; }
  pc = 0x110a0a15; continue;
 }
 0x110a0a15 => {
  { let v: u16 = (cpu.ebp as u16); cpu.w16(0xc8u32.wrapping_add(cpu.ecx), v); }
  pc = 0x110a0a1c; continue;
 }
 0x110a0a1c => {
  { let v: u32 = cpu.ebp; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.esi)), cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110a0a71; continue; }
  pc = 0x110a0a26; continue;
 }
 0x110a0a26 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  if cpu.zf { pc = 0x110a0a5c; continue; }
  pc = 0x110a0a33; continue;
 }
 0x110a0a33 => {
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175030u32); cpu.push(0x110a0a3a); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x1117505cu32); cpu.push(0x110a0a41); cpu.call(t);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 1u32); cpu.eax = v; }
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x11175030u32); cpu.push(0x110a0a53); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175060u32); cpu.push(0x110a0a5a); cpu.call(t);
  pc = 0x110a0a67; continue;
 }
 0x110a0a5c => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(1)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  let t = cpu.r32(0x111750b0u32); cpu.push(0x110a0a67); cpu.call(t);
  pc = 0x110a0a67; continue;
 }
 0x110a0a67 => {
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175058u32); cpu.push(0x110a0a6e); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x110a0a71; continue;
 }
 0x110a0a71 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u16 = (cpu.edi as u16); cpu.w16(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esi), v); }
  pc = 0x110a0a87; continue;
 }
 0x110a0a87 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u16 = (cpu.ebp as u16); cpu.w16(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x110a0a8e; continue;
 }
 0x110a0a8e => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if (cpu.sf != cpu.of) { pc = 0x110a09d4; continue; }
  pc = 0x110a0a9e; continue;
 }
 0x110a0a9e => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x110a0a9f; continue;
 }
 0x110a0a9f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x11175030u32); cpu.esi = v; }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x110a0aaa); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x1117505cu32); cpu.push(0x110a0ab1); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x110a0ab6); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11175054u32); cpu.push(0x110a0abd); cpu.call(t);
  { let v: u32 = cpu.ebp; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110a0acc => {
  { let v: u32 = cpu.ebp; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11171210 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x5cu32); cpu.ecx = v; }
  pc = 0x110a09b0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117121b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117121b); }
 let mut pc: u32 = 0x1117121b;
 loop { match pc {
 0x1117121b => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x68u32); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171226(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171226); }
 let mut pc: u32 = 0x11171226;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11171226 => {
  { let v: u32 = 0x1117a228u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171230(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171230); }
 let mut pc: u32 = 0x11171230;
 loop { match pc {
 0x11171230 => {
  { let v: u32 = 0xffffff54u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117123b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117123b); }
 let mut pc: u32 = 0x1117123b;
 loop { match pc {
 0x1117123b => {
  { let v: u32 = 0xffffff6au32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171246(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171246); }
 let mut pc: u32 = 0x11171246;
 loop { match pc {
 0x11171246 => {
  { let v: u32 = 0xffffff70u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171251(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171251); }
 let mut pc: u32 = 0x11171251;
 loop { match pc {
 0x11171251 => {
  { let v: u32 = 0xffffff54u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1109c150(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117125c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117125c); }
 let mut pc: u32 = 0x1117125c;
 loop { match pc {
 0x1117125c => {
  { let v: u32 = 0xffffff54u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171267(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171267); }
 let mut pc: u32 = 0x11171267;
 loop { match pc {
 0x11171267 => {
  { let v: u32 = 0xffffff6au32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171272(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171272); }
 let mut pc: u32 = 0x11171272;
 loop { match pc {
 0x11171272 => {
  { let v: u32 = 0xffffff70u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117127d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117127d); }
 let mut pc: u32 = 0x1117127d;
 loop { match pc {
 0x1117127d => {
  { let v: u32 = 0xffffff54u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171288(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171288); }
 let mut pc: u32 = 0x11171288;
 loop { match pc {
 0x11171288 => {
  { let v: u32 = 0xffffff6au32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171293(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171293); }
 let mut pc: u32 = 0x11171293;
 loop { match pc {
 0x11171293 => {
  { let v: u32 = 0xffffff70u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117129e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117129e); }
 let mut pc: u32 = 0x1117129e;
 loop { match pc {
 0x1117129e => {
  { let v: u32 = 0xffffff54u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1109c150(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111712a9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111712a9); }
 let mut pc: u32 = 0x111712a9;
 loop { match pc {
 0x111712a9 => {
  { let v: u32 = 0xffffff54u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111712b4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111712b4); }
 let mut pc: u32 = 0x111712b4;
 loop { match pc {
 0x111712b4 => {
  { let v: u32 = 0xffffff6au32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111712bf(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111712bf); }
 let mut pc: u32 = 0x111712bf;
 loop { match pc {
 0x111712bf => {
  { let v: u32 = 0xffffff70u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111712ca(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111712ca); }
 let mut pc: u32 = 0x111712ca;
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
 0x111712ca => {
  { let v: u32 = 0xffffff90u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x11035750; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111712d2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111712d2); }
 let mut pc: u32 = 0x111712d2;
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
 0x111712d2 => {
  { let v: u32 = 0xffffff28u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x1102d050; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111712dd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111712dd); }
 let mut pc: u32 = 0x111712dd;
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
 0x111712dd => {
  { let v: u32 = 0xffffff28u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x110a00c0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111712e8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111712e8); }
 let mut pc: u32 = 0x111712e8;
 loop { match pc {
 0x111712e8 => {
  { let v: u32 = 0xffffff28u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1109ff50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111712f3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111712f3); }
 let mut pc: u32 = 0x111712f3;
 loop { match pc {
 0x110a0230 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = 0x2u32.wrapping_add(cpu.esi); cpu.edi = v; }
  if cpu.zf { pc = 0x110a0270; continue; }
  pc = 0x110a0243; continue;
 }
 0x110a0243 => {
  { cpu.sub32(cpu.r32(0x1acu32.wrapping_add(cpu.eax)), cpu.ebx); }
  if cpu.zf { pc = 0x110a0270; continue; }
  pc = 0x110a024b; continue;
 }
 0x110a024b => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.edi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110a0277; continue; }
  pc = 0x110a025d; continue;
 }
 0x110a025d => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v: u32 = 0x78u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  cpu.push(0x110a026b); f_1100ecc0(cpu);
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x110a0277; continue;
 }
 0x110a0270 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110a0277); f_1101cf50(cpu);
  pc = 0x110a0277; continue;
 }
 0x110a0277 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x110a02a7; continue; }
  pc = 0x110a0280; continue;
 }
 0x110a0280 => {
  { cpu.sub32(cpu.r32(0x1acu32.wrapping_add(cpu.eax)), cpu.ebx); }
  if cpu.zf { pc = 0x110a02a7; continue; }
  pc = 0x110a0288; continue;
 }
 0x110a0288 => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0xau32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0xbu32.wrapping_add(cpu.esi), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u16 = cpu.r16(0x8u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110a02bd; continue; }
  pc = 0x110a029b; continue;
 }
 0x110a029b => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x78u32); cpu.ecx = v; }
  pc = 0x110a02b4; continue;
 }
 0x110a02a7 => {
  { let v: u16 = cpu.r16(0x8u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110a02c2; continue; }
  pc = 0x110a02b0; continue;
 }
 0x110a02b0 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x78u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  pc = 0x110a02b4; continue;
 }
 0x110a02b4 => {
  cpu.push(0x110a02b9); f_1100ecc0(cpu);
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x110a02bd; continue;
 }
 0x110a02bd => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  pc = 0x110a02c2; continue;
 }
 0x110a02c2 => {
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x110a02ed; continue; }
  pc = 0x110a02c6; continue;
 }
 0x110a02c6 => {
  { cpu.sub32(cpu.r32(0x1acu32.wrapping_add(cpu.eax)), cpu.ebx); }
  if cpu.zf { pc = 0x110a02ed; continue; }
  pc = 0x110a02ce; continue;
 }
 0x110a02ce => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0xau32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0xbu32.wrapping_add(cpu.esi), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u16 = cpu.r16(0x8u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110a0303; continue; }
  pc = 0x110a02e1; continue;
 }
 0x110a02e1 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x78u32.wrapping_add(cpu.edx); cpu.ecx = v; }
  pc = 0x110a02fa; continue;
 }
 0x110a02ed => {
  { let v: u16 = cpu.r16(0x8u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110a0308; continue; }
  pc = 0x110a02f6; continue;
 }
 0x110a02f6 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x78u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  pc = 0x110a02fa; continue;
 }
 0x110a02fa => {
  cpu.push(0x110a02ff); f_1100ecc0(cpu);
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x110a0303; continue;
 }
 0x110a0303 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  pc = 0x110a0308; continue;
 }
 0x110a0308 => {
  { let v: u16 = cpu.r16(0x8u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110a0323; continue; }
  pc = 0x110a0311; continue;
 }
 0x110a0311 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x78u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  cpu.push(0x110a031a); f_1100ecc0(cpu);
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  pc = 0x110a0323; continue;
 }
 0x110a0323 => {
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x110a0354; continue; }
  pc = 0x110a0327; continue;
 }
 0x110a0327 => {
  { cpu.sub32(cpu.r32(0x1acu32.wrapping_add(cpu.eax)), cpu.ebx); }
  if cpu.zf { pc = 0x110a0354; continue; }
  pc = 0x110a032f; continue;
 }
 0x110a032f => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.edi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110a035b; continue; }
  pc = 0x110a0341; continue;
 }
 0x110a0341 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { let v: u32 = 0x78u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  cpu.push(0x110a034f); f_1100ecc0(cpu);
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x110a035b; continue;
 }
 0x110a0354 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110a035b); f_1101cf50(cpu);
  pc = 0x110a035b; continue;
 }
 0x110a035b => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x110a0376; continue; }
  pc = 0x110a0364; continue;
 }
 0x110a0364 => {
  { cpu.sub32(cpu.r32(0x1acu32.wrapping_add(cpu.eax)), cpu.ebx); }
  if cpu.zf { pc = 0x110a0376; continue; }
  pc = 0x110a036c; continue;
 }
 0x110a036c => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x4u32.wrapping_add(cpu.edi), v); }
  pc = 0x110a0376; continue;
 }
 0x110a0376 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110a037d); f_1101cf50(cpu);
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.edi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110a0397; continue; }
  pc = 0x110a0385; continue;
 }
 0x110a0385 => {
  { let v: u32 = cpu.r32(0x11185664u32); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.add32(cpu.ecx, 0x78u32); cpu.ecx = v; }
  cpu.push(0x110a0394); f_1100ecc0(cpu);
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x110a0397; continue;
 }
 0x110a0397 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x111712f3 => {
  { let v: u32 = 0xffffff28u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x110a0230; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111712fe(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111712fe); }
 let mut pc: u32 = 0x111712fe;
 loop { match pc {
 0x111712fe => {
  { let v: u32 = 0xffffff28u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171309(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171309); }
 let mut pc: u32 = 0x11171309;
 loop { match pc {
 0x11171309 => {
  { let v: u32 = 0xffffff30u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171314(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171314); }
 let mut pc: u32 = 0x11171314;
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
 0x11171314 => {
  { let v: u32 = 0xffffff28u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x110a03a0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117131f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117131f); }
 let mut pc: u32 = 0x1117131f;
 loop { match pc {
 0x1117131f => {
  { let v: u32 = 0xffffff28u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117132a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117132a); }
 let mut pc: u32 = 0x1117132a;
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
 0x1117132a => {
  { let v: u32 = 0xfffffef0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x110a0520; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171335(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171335); }
 let mut pc: u32 = 0x11171335;
 loop { match pc {
 0x11171335 => {
  { let v: u32 = 0xffffffc4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1109c150(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117133d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117133d); }
 let mut pc: u32 = 0x1117133d;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1117133d => {
  { let v: u32 = 0x1117a258u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171350(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171350); }
 let mut pc: u32 = 0x11171350;
 loop { match pc {
 0x11171350 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x2u32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117135b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117135b); }
 let mut pc: u32 = 0x1117135b;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1117135b => {
  { let v: u32 = 0x1117a340u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171370(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171370); }
 let mut pc: u32 = 0x11171370;
 loop { match pc {
 0x11171370 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x2u32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117137b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117137b); }
 let mut pc: u32 = 0x1117137b;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1117137b => {
  { let v: u32 = 0x1117a368u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171390(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171390); }
 let mut pc: u32 = 0x11171390;
 loop { match pc {
 0x11171390 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_11034de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171398(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171398); }
 let mut pc: u32 = 0x11171398;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11171398 => {
  { let v: u32 = 0x1117a390u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111713b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111713b0); }
 let mut pc: u32 = 0x111713b0;
 loop { match pc {
 0x111713b0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x2u32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111713bb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111713bb); }
 let mut pc: u32 = 0x111713bb;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x111713bb => {
  { let v: u32 = 0x1117a3b8u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111713d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111713d0); }
 let mut pc: u32 = 0x111713d0;
 loop { match pc {
 0x111713d0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x30u32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111713db(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111713db); }
 let mut pc: u32 = 0x111713db;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x111713db => {
  { let v: u32 = 0x1117a3e0u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111713f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111713f0); }
 let mut pc: u32 = 0x111713f0;
 loop { match pc {
 0x111713f0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111713f8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111713f8); }
 let mut pc: u32 = 0x111713f8;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x111713f8 => {
  { let v: u32 = 0x1117a408u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171410(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171410); }
 let mut pc: u32 = 0x11171410;
 loop { match pc {
 0x11171410 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x28u32); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117141b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117141b); }
 let mut pc: u32 = 0x1117141b;
 loop { match pc {
 0x1117141b => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171423(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171423); }
 let mut pc: u32 = 0x11171423;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11171423 => {
  { let v: u32 = 0x1117a430u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171430(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171430); }
 let mut pc: u32 = 0x11171430;
 loop { match pc {
 0x11171430 => {
  { let v: u32 = 0xffffff2cu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117143b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117143b); }
 let mut pc: u32 = 0x1117143b;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1117143b => {
  { let v: u32 = 0x1117a460u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171450(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171450); }
 let mut pc: u32 = 0x11171450;
 loop { match pc {
 0x11171450 => {
  { let v: u32 = 0xffffffb8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171458(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171458); }
 let mut pc: u32 = 0x11171458;
 loop { match pc {
 0x11171458 => {
  { let v: u32 = 0xffffffacu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171460(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171460); }
 let mut pc: u32 = 0x11171460;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11171460 => {
  { let v: u32 = 0x1117a488u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171470(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171470); }
 let mut pc: u32 = 0x11171470;
 loop { match pc {
 0x11171470 => {
  { let v: u32 = cpu.r32(0xffffffbcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffc0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1117147d); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171481(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171481); }
 let mut pc: u32 = 0x11171481;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11171481 => {
  { let v: u32 = 0x1117a4b8u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171490(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171490); }
 let mut pc: u32 = 0x11171490;
 loop { match pc {
 0x11171490 => {
  { let v: u32 = 0xffffff6au32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117149b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117149b); }
 let mut pc: u32 = 0x1117149b;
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
 0x1117149b => {
  { let v: u32 = 0xffffff60u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x1102bba0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111714a6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111714a6); }
 let mut pc: u32 = 0x111714a6;
 loop { match pc {
 0x111714a6 => {
  { let v: u32 = cpu.r32(0xffffff70u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111714b1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111714b1); }
 let mut pc: u32 = 0x111714b1;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x111714b1 => {
  { let v: u32 = 0x1117a4e0u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111714c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111714c0); }
 let mut pc: u32 = 0x111714c0;
 loop { match pc {
 0x111714c0 => {
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11012240(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111714c8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111714c8); }
 let mut pc: u32 = 0x111714c8;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x111714c8 => {
  { let v: u32 = 0x1117a518u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111714e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111714e0); }
 let mut pc: u32 = 0x111714e0;
 loop { match pc {
 0x111714e0 => {
  { let v: u32 = 0xffffff48u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111714eb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111714eb); }
 let mut pc: u32 = 0x111714eb;
 loop { match pc {
 0x111714eb => {
  { let v: u32 = 0xffffff5eu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111714f6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111714f6); }
 let mut pc: u32 = 0x111714f6;
 loop { match pc {
 0x111714f6 => {
  { let v: u32 = 0xffffff64u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171501(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171501); }
 let mut pc: u32 = 0x11171501;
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
 0x11171501 => {
  { let v: u32 = 0xffffff48u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x11035750; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117150c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117150c); }
 let mut pc: u32 = 0x1117150c;
 loop { match pc {
 0x1117150c => {
  { let v: u32 = 0xffffff48u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171517(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171517); }
 let mut pc: u32 = 0x11171517;
 loop { match pc {
 0x11171517 => {
  { let v: u32 = 0xffffff5eu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171522(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171522); }
 let mut pc: u32 = 0x11171522;
 loop { match pc {
 0x11171522 => {
  { let v: u32 = 0xffffff64u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117152d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117152d); }
 let mut pc: u32 = 0x1117152d;
 loop { match pc {
 0x1117152d => {
  { let v: u32 = cpu.r32(0xffffff44u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171538(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171538); }
 let mut pc: u32 = 0x11171538;
 loop { match pc {
 0x11171538 => {
  { let v: u32 = cpu.r32(0xffffff44u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171543(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171543); }
 let mut pc: u32 = 0x11171543;
 loop { match pc {
 0x11171543 => {
  { let v: u32 = 0xffffff4au32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117154e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117154e); }
 let mut pc: u32 = 0x1117154e;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1117154e => {
  { let v: u32 = 0x1117a540u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171560(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171560); }
 let mut pc: u32 = 0x11171560;
 loop { match pc {
 0x11171560 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x3cu32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117156b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117156b); }
 let mut pc: u32 = 0x1117156b;
 loop { match pc {
 0x1117156b => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x48u32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171576(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171576); }
 let mut pc: u32 = 0x11171576;
 loop { match pc {
 0x11171576 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x54u32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171581(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171581); }
 let mut pc: u32 = 0x11171581;
 loop { match pc {
 0x11171581 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x60u32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117158c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117158c); }
 let mut pc: u32 = 0x1117158c;
 loop { match pc {
 0x1117158c => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x6cu32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171597(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171597); }
 let mut pc: u32 = 0x11171597;
 loop { match pc {
 0x11171597 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x78u32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111715a2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111715a2); }
 let mut pc: u32 = 0x111715a2;
 loop { match pc {
 0x111715a2 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x84u32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111715b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111715b0); }
 let mut pc: u32 = 0x111715b0;
 loop { match pc {
 0x111715b0 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111715b8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111715b8); }
 let mut pc: u32 = 0x111715b8;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x111715b8 => {
  { let v: u32 = 0x1117a5b0u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111715d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111715d0); }
 let mut pc: u32 = 0x111715d0;
 loop { match pc {
 0x111715d0 => {
  { let v: u32 = 0xffffffb4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111715d8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111715d8); }
 let mut pc: u32 = 0x111715d8;
 loop { match pc {
 0x111715d8 => {
  { let v: u32 = 0xffffffbcu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111715e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111715e0); }
 let mut pc: u32 = 0x111715e0;
 loop { match pc {
 0x111715e0 => {
  { let v: u32 = 0xffffffb4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034f60(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111715e8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111715e8); }
 let mut pc: u32 = 0x111715e8;
 loop { match pc {
 0x111715e8 => {
  { let v: u32 = 0xffffffb4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111715f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111715f0); }
 let mut pc: u32 = 0x111715f0;
 loop { match pc {
 0x111715f0 => {
  { let v: u32 = 0xffffffbcu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111715f8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111715f8); }
 let mut pc: u32 = 0x111715f8;
 loop { match pc {
 0x111715f8 => {
  { let v: u32 = cpu.r32(0xffffff98u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171600(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171600); }
 let mut pc: u32 = 0x11171600;
 loop { match pc {
 0x11171600 => {
  { let v: u32 = 0xffffffb4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171608(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171608); }
 let mut pc: u32 = 0x11171608;
 loop { match pc {
 0x11171608 => {
  { let v: u32 = 0xffffffbcu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171610(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171610); }
 let mut pc: u32 = 0x11171610;
 loop { match pc {
 0x11171610 => {
  { let v: u32 = cpu.r32(0xffffff98u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171618(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171618); }
 let mut pc: u32 = 0x11171618;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11171618 => {
  { let v: u32 = 0x1117a610u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171630(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171630); }
 let mut pc: u32 = 0x11171630;
 loop { match pc {
 0x11171630 => {
  { let v: u32 = 0xffffffaau32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171638(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171638); }
 let mut pc: u32 = 0x11171638;
 loop { match pc {
 0x11171638 => {
  { let v: u32 = 0xffffffa8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171640(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171640); }
 let mut pc: u32 = 0x11171640;
 loop { match pc {
 0x11171640 => {
  { let v: u32 = 0xffffffb0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171648(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171648); }
 let mut pc: u32 = 0x11171648;
 loop { match pc {
 0x11171648 => {
  { let v: u32 = 0xffffffa8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034f60(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171650(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171650); }
 let mut pc: u32 = 0x11171650;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11171650 => {
  { let v: u32 = 0x1117a678u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171660(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171660); }
 let mut pc: u32 = 0x11171660;
 loop { match pc {
 0x11171660 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1117166d); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171671(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171671); }
 let mut pc: u32 = 0x11171671;
 loop { match pc {
 0x11171671 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x138u32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117167f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117167f); }
 let mut pc: u32 = 0x1117167f;
 loop { match pc {
 0x1117167f => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x13eu32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117168d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117168d); }
 let mut pc: u32 = 0x1117168d;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1117168d => {
  { let v: u32 = 0x1117a6b8u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111716a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111716a0); }
 let mut pc: u32 = 0x111716a0;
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
 0x111716a0 => {
  { let v: u32 = 0xffffff84u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x1102d050; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111716a8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111716a8); }
 let mut pc: u32 = 0x111716a8;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x111716a8 => {
  { let v: u32 = 0x1117a6f0u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111716c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111716c0); }
 let mut pc: u32 = 0x111716c0;
 loop { match pc {
 0x111716c0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x111716cd); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111716d1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111716d1); }
 let mut pc: u32 = 0x111716d1;
 loop { match pc {
 0x111716d1 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x138u32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111716df(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111716df); }
 let mut pc: u32 = 0x111716df;
 loop { match pc {
 0x111716df => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x13eu32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111716ed(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111716ed); }
 let mut pc: u32 = 0x111716ed;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x111716ed => {
  { let v: u32 = 0x1117a718u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171700(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171700); }
 let mut pc: u32 = 0x11171700;
 loop { match pc {
 0x11171700 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1117170d); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171711(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171711); }
 let mut pc: u32 = 0x11171711;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11171711 => {
  { let v: u32 = 0x1117a750u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171720(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171720); }
 let mut pc: u32 = 0x11171720;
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
 0x11171720 => {
  { let v: u32 = 0xffffffa4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x110b4930; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171728(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171728); }
 let mut pc: u32 = 0x11171728;
 loop { match pc {
 0x11171728 => {
  { let v: u32 = 0xffffffa6u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171730(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171730); }
 let mut pc: u32 = 0x11171730;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11171730 => {
  { let v: u32 = 0x1117a778u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171740(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171740); }
 let mut pc: u32 = 0x11171740;
 loop { match pc {
 0x11171740 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x2u32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117174b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117174b); }
 let mut pc: u32 = 0x1117174b;
 loop { match pc {
 0x1117174b => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x8u32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171756(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171756); }
 let mut pc: u32 = 0x11171756;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11171756 => {
  { let v: u32 = 0x1117a7a8u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171760(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171760); }
 let mut pc: u32 = 0x11171760;
 loop { match pc {
 0x11171760 => {
  { let v: u32 = 0xffffff28u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117176b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117176b); }
 let mut pc: u32 = 0x1117176b;
 loop { match pc {
 0x1117176b => {
  { let v: u32 = 0xffffff3eu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171776(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171776); }
 let mut pc: u32 = 0x11171776;
 loop { match pc {
 0x11171776 => {
  { let v: u32 = 0xffffff44u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171781(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171781); }
 let mut pc: u32 = 0x11171781;
 loop { match pc {
 0x11171781 => {
  { let v: u32 = 0xffffff28u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1109c150(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117178c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117178c); }
 let mut pc: u32 = 0x1117178c;
 loop { match pc {
 0x1117178c => {
  { let v: u32 = 0xffffffa2u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1109c150(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171794(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171794); }
 let mut pc: u32 = 0x11171794;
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
 0x11171794 => {
  { let v: u32 = 0xffffff68u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x110b5590; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117179f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117179f); }
 let mut pc: u32 = 0x1117179f;
 loop { match pc {
 0x1117179f => {
  { let v: u32 = cpu.r32(0xffffff4cu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_11034de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111717aa(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111717aa); }
 let mut pc: u32 = 0x111717aa;
 loop { match pc {
 0x111717aa => {
  { let v: u32 = cpu.r32(0xffffff4cu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x16u32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111717b8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111717b8); }
 let mut pc: u32 = 0x111717b8;
 loop { match pc {
 0x111717b8 => {
  { let v: u32 = cpu.r32(0xffffff4cu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x1cu32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111717c6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111717c6); }
 let mut pc: u32 = 0x111717c6;
 loop { match pc {
 0x111717c6 => {
  { let v: u32 = 0xffffff28u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11034de0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111717d1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111717d1); }
 let mut pc: u32 = 0x111717d1;
 loop { match pc {
 0x111717d1 => {
  { let v: u32 = 0xffffff3eu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111717dc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111717dc); }
 let mut pc: u32 = 0x111717dc;
 loop { match pc {
 0x111717dc => {
  { let v: u32 = 0xffffff2au32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111717e7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111717e7); }
 let mut pc: u32 = 0x111717e7;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x111717e7 => {
  { let v: u32 = 0x1117a7d8u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171800(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171800); }
 let mut pc: u32 = 0x11171800;
 loop { match pc {
 0x11171800 => {
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171808(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171808); }
 let mut pc: u32 = 0x11171808;
 loop { match pc {
 0x11171808 => {
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xcu32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171813(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171813); }
 let mut pc: u32 = 0x11171813;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11171813 => {
  { let v: u32 = 0x1117a858u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171820(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171820); }
 let mut pc: u32 = 0x11171820;
 loop { match pc {
 0x11171820 => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1117182d); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171831(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171831); }
 let mut pc: u32 = 0x11171831;
 loop { match pc {
 0x11171831 => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1117183e); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171842(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171842); }
 let mut pc: u32 = 0x11171842;
 loop { match pc {
 0x11171842 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101e1f0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117184a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117184a); }
 let mut pc: u32 = 0x1117184a;
 loop { match pc {
 0x1117184a => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x54u32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171855(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171855); }
 let mut pc: u32 = 0x11171855;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11171855 => {
  { let v: u32 = 0x1117a888u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171860(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171860); }
 let mut pc: u32 = 0x11171860;
 loop { match pc {
 0x11171860 => {
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11171869); f_11162dd8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117186b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117186b); }
 let mut pc: u32 = 0x1117186b;
 loop { match pc {
 0x1117186b => {
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171873(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171873); }
 let mut pc: u32 = 0x11171873;
 loop { match pc {
 0x11171873 => {
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xcu32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117187e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117187e); }
 let mut pc: u32 = 0x1117187e;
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
 0x1117187e => {
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x18u32); cpu.ecx = v; }
  pc = 0x110b8b40; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171889(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171889); }
 let mut pc: u32 = 0x11171889;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11171889 => {
  { let v: u32 = 0x1117a8c8u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111718a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111718a0); }
 let mut pc: u32 = 0x111718a0;
 loop { match pc {
 0x111718a0 => {
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111718a8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111718a8); }
 let mut pc: u32 = 0x111718a8;
 loop { match pc {
 0x111718a8 => {
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xcu32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111718b3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111718b3); }
 let mut pc: u32 = 0x111718b3;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x111718b3 => {
  { let v: u32 = 0x1117a908u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111718c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111718c0); }
 let mut pc: u32 = 0x111718c0;
 loop { match pc {
 0x111718c0 => {
  { let v: u32 = 0xfffffe6au32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111718cb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111718cb); }
 let mut pc: u32 = 0x111718cb;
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
 0x111718cb => {
  { let v: u32 = 0xfffffe60u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x1102bba0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111718d6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111718d6); }
 let mut pc: u32 = 0x111718d6;
 loop { match pc {
 0x111718d6 => {
  { let v: u32 = cpu.r32(0xfffffe48u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111718e1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111718e1); }
 let mut pc: u32 = 0x111718e1;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x111718e1 => {
  { let v: u32 = 0x1117a938u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111718f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111718f0); }
 let mut pc: u32 = 0x111718f0;
 loop { match pc {
 0x111718f0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101e1f0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111718f8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111718f8); }
 let mut pc: u32 = 0x111718f8;
 loop { match pc {
 0x111718f8 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x54u32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171903(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171903); }
 let mut pc: u32 = 0x11171903;
 loop { match pc {
 0x11171903 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x60u32); cpu.ecx = v; }
  f_110ddc30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117190e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117190e); }
 let mut pc: u32 = 0x1117190e;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1117190e => {
  { let v: u32 = 0x1117a970u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171920(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171920); }
 let mut pc: u32 = 0x11171920;
 loop { match pc {
 0x11171920 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1117192d); f_1101d430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171931(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171931); }
 let mut pc: u32 = 0x11171931;
 loop { match pc {
 0x11171931 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x3au32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117193c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117193c); }
 let mut pc: u32 = 0x1117193c;
 loop { match pc {
 0x1117193c => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x40u32); cpu.ecx = v; }
  f_1101cf50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171947(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171947); }
 let mut pc: u32 = 0x11171947;
 loop { match pc {
 0x11171947 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_110c5480(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117194f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117194f); }
 let mut pc: u32 = 0x1117194f;
 loop { match pc {
 0x1117194f => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x17au32); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1117195d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1117195d); }
 let mut pc: u32 = 0x1117195d;
 loop { match pc {
 0x1117195d => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1101d040(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171965(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171965); }
 let mut pc: u32 = 0x11171965;
 loop { match pc {
 0x11161451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11161477); f_1116593a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11171965 => {
  { let v: u32 = 0x1117a9a8u32; cpu.eax = v; }
  pc = 0x11161451; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11171970(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11171970); }
 let mut pc: u32 = 0x11171970;
 loop { match pc {
 0x11171970 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_110c5480(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
