#![allow(warnings)]
use recomp_runtime::Cpu;
use super::*;

pub fn f_12001000(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12001000); }
 let mut pc: u32 = 0x12001000;
 loop { match pc {
 0x12001000 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12001010(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12001010); }
 let mut pc: u32 = 0x12001010;
 loop { match pc {
 0x12001010 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x120010a5; continue; }
  pc = 0x1200101d; continue;
 }
 0x1200101d => {
  let t = cpu.r32(0x12004004u32); cpu.push(0x12001023); cpu.call(t);
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x12005378u32, v); }
  cpu.push(0x1200102f); f_12001a44(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x12001070; continue; }
  pc = 0x12001034; continue;
 }
 0x12001034 => {
  { let v: u32 = cpu.r32(0x12005378u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x12005379u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { let v: u32 = cpu.shr32(cpu.r32(0x12005378u32), 16u32); cpu.w32(0x12005378u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x12005380u32, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x12005384u32, v); }
  { let v: u32 = cpu.shl32(cpu.eax, 8u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1200537cu32, v); }
  cpu.push(0x12001067); f_120012d7(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x12001074; continue; }
  pc = 0x1200106b; continue;
 }
 0x1200106b => {
  cpu.push(0x12001070); f_12001a80(cpu);
  pc = 0x12001070; continue;
 }
 0x12001070 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x120010e6; continue;
 }
 0x12001074 => {
  let t = cpu.r32(0x12004058u32); cpu.push(0x1200107a); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x120058d8u32, v); }
  cpu.push(0x12001084); f_12001912(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x12005364u32, v); }
  cpu.push(0x1200108e); f_120013fc(cpu);
  cpu.push(0x12001093); f_120016c5(cpu);
  cpu.push(0x12001098); f_1200160c(cpu);
  cpu.push(0x1200109d); f_120011b9(cpu);
  { let v: u32 = cpu.inc32(cpu.r32(0x12005360u32)); cpu.w32(0x12005360u32, v); }
  pc = 0x120010e3; continue;
 }
 0x120010a5 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.zf { pc = 0x120010d7; continue; }
  pc = 0x120010ab; continue;
 }
 0x120010ab => {
  { cpu.sub32(cpu.r32(0x12005360u32), cpu.ecx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x12001070; continue; }
  pc = 0x120010b3; continue;
 }
 0x120010b3 => {
  { let v: u32 = cpu.dec32(cpu.r32(0x12005360u32)); cpu.w32(0x12005360u32, v); }
  { cpu.sub32(cpu.r32(0x120053b0u32), cpu.ecx); }
  if !cpu.zf { pc = 0x120010c6; continue; }
  pc = 0x120010c1; continue;
 }
 0x120010c1 => {
  cpu.push(0x120010c6); f_120011f7(cpu);
  pc = 0x120010c6; continue;
 }
 0x120010c6 => {
  cpu.push(0x120010cb); f_120015b8(cpu);
  cpu.push(0x120010d0); f_1200132b(cpu);
  cpu.push(0x120010d5); f_12001a80(cpu);
  pc = 0x120010e3; continue;
 }
 0x120010d7 => {
  { cpu.sub32(cpu.eax, 0x3u32); }
  if !cpu.zf { pc = 0x120010e3; continue; }
  pc = 0x120010dc; continue;
 }
 0x120010dc => {
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x120010e2); f_1200135c(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x120010e3; continue;
 }
 0x120010e3 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x120010e6; continue;
 }
 0x120010e6 => {
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120010e9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120010e9); }
 let mut pc: u32 = 0x120010e9;
 loop { match pc {
 0x120010e9 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x12001105; continue; }
  pc = 0x120010fc; continue;
 }
 0x120010fc => {
  { cpu.sub32(cpu.r32(0x12005360u32), 0x0u32); }
  pc = 0x1200112b; continue;
 }
 0x12001105 => {
  { cpu.sub32(cpu.esi, 0x1u32); }
  if cpu.zf { pc = 0x1200110f; continue; }
  pc = 0x1200110a; continue;
 }
 0x1200110a => {
  { cpu.sub32(cpu.esi, 0x2u32); }
  if !cpu.zf { pc = 0x12001131; continue; }
  pc = 0x1200110f; continue;
 }
 0x1200110f => {
  { let v: u32 = cpu.r32(0x120058dcu32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12001121; continue; }
  pc = 0x12001118; continue;
 }
 0x12001118 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.eax; cpu.push(0x1200111d); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1200112d; continue; }
  pc = 0x12001121; continue;
 }
 0x12001121 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x12001129); f_12001010(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  pc = 0x1200112b; continue;
 }
 0x1200112b => {
  if !cpu.zf { pc = 0x12001131; continue; }
  pc = 0x1200112d; continue;
 }
 0x1200112d => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1200117f; continue;
 }
 0x12001131 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x12001139); f_12001000(cpu);
  { cpu.sub32(cpu.esi, 0x1u32); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x1200114d; continue; }
  pc = 0x12001141; continue;
 }
 0x12001141 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1200117c; continue; }
  pc = 0x12001145; continue;
 }
 0x12001145 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1200114d); f_12001010(cpu);
  pc = 0x1200114d; continue;
 }
 0x1200114d => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x12001156; continue; }
  pc = 0x12001151; continue;
 }
 0x12001151 => {
  { cpu.sub32(cpu.esi, 0x3u32); }
  if !cpu.zf { pc = 0x1200117c; continue; }
  pc = 0x12001156; continue;
 }
 0x12001156 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1200115e); f_12001010(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x12001165; continue; }
  pc = 0x12001162; continue;
 }
 0x12001162 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)) & cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x12001165; continue;
 }
 0x12001165 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x1200117c; continue; }
  pc = 0x1200116b; continue;
 }
 0x1200116b => {
  { let v: u32 = cpu.r32(0x120058dcu32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1200117c; continue; }
  pc = 0x12001174; continue;
 }
 0x12001174 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.eax; cpu.push(0x12001179); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1200117c; continue;
 }
 0x1200117c => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x1200117f; continue;
 }
 0x1200117f => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12001186(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12001186); }
 let mut pc: u32 = 0x12001186;
 loop { match pc {
 0x12001186 => {
  { let v: u32 = cpu.r32(0x1200536cu32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if cpu.zf { pc = 0x1200119d; continue; }
  pc = 0x12001190; continue;
 }
 0x12001190 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x120011a2; continue; }
  pc = 0x12001194; continue;
 }
 0x12001194 => {
  { cpu.sub32(cpu.r32(0x12005370u32), 0x1u32); }
  if !cpu.zf { pc = 0x120011a2; continue; }
  pc = 0x1200119d; continue;
 }
 0x1200119d => {
  cpu.push(0x120011a2); f_12001af5(cpu);
  pc = 0x120011a2; continue;
 }
 0x120011a2 => {
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x120011ab); f_12001b2e(cpu);
  { let v = 0xffu32; cpu.push(v); }
  let t = cpu.r32(0x12005030u32); cpu.push(0x120011b6); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120011b9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120011b9); }
 let mut pc: u32 = 0x120011b9;
 loop { match pc {
 0x120011b9 => {
  { let v: u32 = cpu.r32(0x120058d4u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x120011c4; continue; }
  pc = 0x120011c2; continue;
 }
 0x120011c2 => {
  let t = cpu.eax; cpu.push(0x120011c4); cpu.call(t);
  pc = 0x120011c4; continue;
 }
 0x120011c4 => {
  { let v = 0x12005010u32; cpu.push(v); }
  { let v = 0x12005008u32; cpu.push(v); }
  cpu.push(0x120011d3); f_120012bd(cpu);
  { let v = 0x12005004u32; cpu.push(v); }
  { let v = 0x12005000u32; cpu.push(v); }
  cpu.push(0x120011e2); f_120012bd(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120011e6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120011e6); }
 let mut pc: u32 = 0x120011e6;
 loop { match pc {
 0x120011e6 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x120011f3); f_12001206(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120011f7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120011f7); }
 let mut pc: u32 = 0x120011f7;
 loop { match pc {
 0x120011f7 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x12001202); f_12001206(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12001206(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12001206); }
 let mut pc: u32 = 0x12001206;
 loop { match pc {
 0x12001206 => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1200120c); f_120012ab(cpu);
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.sub32(cpu.r32(0x120053b4u32), cpu.edi); }
  if !cpu.zf { pc = 0x12001228; continue; }
  pc = 0x12001217; continue;
 }
 0x12001217 => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.push(v); }
  let t = cpu.r32(0x12004010u32); cpu.push(0x12001221); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x1200400cu32); cpu.push(0x12001228); cpu.call(t);
  pc = 0x12001228; continue;
 }
 0x12001228 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.esp)), 0x0u32); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x120053b0u32, v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x120053acu32, v); }
  if !cpu.zf { pc = 0x1200127c; continue; }
  pc = 0x12001240; continue;
 }
 0x12001240 => {
  { let v: u32 = cpu.r32(0x120058d0u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1200126b; continue; }
  pc = 0x12001249; continue;
 }
 0x12001249 => {
  { let v: u32 = cpu.r32(0x120058ccu32); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ecx); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.cf { pc = 0x1200126a; continue; }
  pc = 0x12001257; continue;
 }
 0x12001257 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1200125f; continue; }
  pc = 0x1200125d; continue;
 }
 0x1200125d => {
  let t = cpu.eax; cpu.push(0x1200125f); cpu.call(t);
  pc = 0x1200125f; continue;
 }
 0x1200125f => {
  { let v: u32 = cpu.esi.wrapping_sub(0x4u32); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.r32(0x120058d0u32)); }
  if !cpu.cf { pc = 0x12001257; continue; }
  pc = 0x1200126a; continue;
 }
 0x1200126a => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x1200126b; continue;
 }
 0x1200126b => {
  { let v = 0x12005018u32; cpu.push(v); }
  { let v = 0x12005014u32; cpu.push(v); }
  cpu.push(0x1200127a); f_120012bd(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1200127c; continue;
 }
 0x1200127c => {
  { let v = 0x12005020u32; cpu.push(v); }
  { let v = 0x1200501cu32; cpu.push(v); }
  cpu.push(0x1200128b); f_120012bd(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  if cpu.zf { pc = 0x12001299; continue; }
  pc = 0x12001292; continue;
 }
 0x12001292 => {
  cpu.push(0x12001297); f_120012b4(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12001299 => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.w32(0x120053b4u32, v); }
  let t = cpu.r32(0x12004008u32); cpu.push(0x120012a9); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120012ab(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120012ab); }
 let mut pc: u32 = 0x120012ab;
 loop { match pc {
 0x120012ab => {
  { let v = 0xdu32; cpu.push(v); }
  cpu.push(0x120012b2); f_12001d16(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120012b4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120012b4); }
 let mut pc: u32 = 0x120012b4;
 loop { match pc {
 0x120012b4 => {
  { let v = 0xdu32; cpu.push(v); }
  cpu.push(0x120012bb); f_12001d77(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120012bd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120012bd); }
 let mut pc: u32 = 0x120012bd;
 loop { match pc {
 0x120012bd => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  pc = 0x120012c2; continue;
 }
 0x120012c2 => {
  { cpu.sub32(cpu.esi, cpu.r32(0xcu32.wrapping_add(cpu.esp))); }
  if !cpu.cf { pc = 0x120012d5; continue; }
  pc = 0x120012c8; continue;
 }
 0x120012c8 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x120012d0; continue; }
  pc = 0x120012ce; continue;
 }
 0x120012ce => {
  let t = cpu.eax; cpu.push(0x120012d0); cpu.call(t);
  pc = 0x120012d0; continue;
 }
 0x120012d0 => {
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  pc = 0x120012c2; continue;
 }
 0x120012d5 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120012d7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120012d7); }
 let mut pc: u32 = 0x120012d7;
 loop { match pc {
 0x120012d7 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x120012dd); f_12001c81(cpu);
  let t = cpu.r32(0x1200401cu32); cpu.push(0x120012e3); cpu.call(t);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.eax; cpu.w32(0x12005034u32, v); }
  if cpu.zf { pc = 0x12001327; continue; }
  pc = 0x120012ed; continue;
 }
 0x120012ed => {
  { let v = 0x74u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x120012f6); f_12001d8c(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x12001327; continue; }
  pc = 0x120012fe; continue;
 }
 0x120012fe => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x12005034u32); cpu.push(v); }
  let t = cpu.r32(0x12004018u32); cpu.push(0x1200130b); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12001327; continue; }
  pc = 0x1200130f; continue;
 }
 0x1200130f => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x12001315); f_12001349(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  let t = cpu.r32(0x12004014u32); cpu.push(0x1200131c); cpu.call(t);
  { let v: u32 = cpu.or32(cpu.r32(0x4u32.wrapping_add(cpu.esi)), 0xffffffffu32); cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12001327 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1200132b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1200132b); }
 let mut pc: u32 = 0x1200132b;
 loop { match pc {
 0x1200132b => {
  cpu.push(0x12001330); f_12001caa(cpu);
  { let v: u32 = cpu.r32(0x12005034u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x12001348; continue; }
  pc = 0x1200133a; continue;
 }
 0x1200133a => {
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x12004020u32); cpu.push(0x12001341); cpu.call(t);
  { let v: u32 = cpu.or32(cpu.r32(0x12005034u32), 0xffffffffu32); cpu.w32(0x12005034u32, v); }
  pc = 0x12001348; continue;
 }
 0x12001348 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12001349(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12001349); }
 let mut pc: u32 = 0x12001349;
 loop { match pc {
 0x12001349 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x120051b0u32; cpu.w32(0x50u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x1u32; cpu.w32(0x14u32.wrapping_add(cpu.eax), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1200135c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1200135c); }
 let mut pc: u32 = 0x1200135c;
 loop { match pc {
 0x1200135c => {
  { let v: u32 = cpu.r32(0x12005034u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x120013fb; continue; }
  pc = 0x1200136a; continue;
 }
 0x1200136a => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x12001380; continue; }
  pc = 0x12001373; continue;
 }
 0x12001373 => {
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x12004024u32); cpu.push(0x1200137a); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x120013ec; continue; }
  pc = 0x12001380; continue;
 }
 0x12001380 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1200138e; continue; }
  pc = 0x12001387; continue;
 }
 0x12001387 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1200138d); f_12001e19(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1200138e; continue;
 }
 0x1200138e => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1200139c; continue; }
  pc = 0x12001395; continue;
 }
 0x12001395 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1200139b); f_12001e19(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1200139c; continue;
 }
 0x1200139c => {
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x120013aa; continue; }
  pc = 0x120013a3; continue;
 }
 0x120013a3 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x120013a9); f_12001e19(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x120013aa; continue;
 }
 0x120013aa => {
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x120013b8; continue; }
  pc = 0x120013b1; continue;
 }
 0x120013b1 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x120013b7); f_12001e19(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x120013b8; continue;
 }
 0x120013b8 => {
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x120013c6; continue; }
  pc = 0x120013bf; continue;
 }
 0x120013bf => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x120013c5); f_12001e19(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x120013c6; continue;
 }
 0x120013c6 => {
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x120013d4; continue; }
  pc = 0x120013cd; continue;
 }
 0x120013cd => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x120013d3); f_12001e19(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x120013d4; continue;
 }
 0x120013d4 => {
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x120051b0u32); }
  if cpu.zf { pc = 0x120013e5; continue; }
  pc = 0x120013de; continue;
 }
 0x120013de => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x120013e4); f_12001e19(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x120013e5; continue;
 }
 0x120013e5 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x120013eb); f_12001e19(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x120013ec; continue;
 }
 0x120013ec => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x12005034u32); cpu.push(v); }
  let t = cpu.r32(0x12004018u32); cpu.push(0x120013fa); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x120013fb; continue;
 }
 0x120013fb => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120013fc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120013fc); }
 let mut pc: u32 = 0x120013fc;
 loop { match pc {
 0x120013fc => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x48u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x480u32; cpu.push(v); }
  cpu.push(0x1200140f); f_12001e61(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x1200141e; continue; }
  pc = 0x12001416; continue;
 }
 0x12001416 => {
  { let v = 0x1bu32; cpu.push(v); }
  cpu.push(0x1200141d); f_12001186(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1200141e; continue;
 }
 0x1200141e => {
  { let v: u32 = cpu.esi; cpu.w32(0x120057c0u32, v); }
  { let v: u32 = 0x20u32; cpu.w32(0x120058c0u32, v); }
  { let v: u32 = 0x480u32.wrapping_add(cpu.esi); cpu.eax = v; }
  pc = 0x12001434; continue;
 }
 0x12001434 => {
  { cpu.sub32(cpu.esi, cpu.eax); }
  if !cpu.cf { pc = 0x12001456; continue; }
  pc = 0x12001438; continue;
 }
 0x12001438 => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.esi)) & 0x0u8; cpu.w8(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) | 0xffffffffu32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)) & 0x0u32; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = 0xau8; cpu.w8(0x5u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x120057c0u32); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x24u32); cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x480u32); cpu.eax = v; }
  pc = 0x12001434; continue;
 }
 0x12001456 => {
  { let v: u32 = 0xffffffb8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x12004034u32); cpu.push(0x12001460); cpu.call(t);
  { cpu.sub16(cpu.r16(0xffffffeau32.wrapping_add(cpu.ebp)), 0x0u16); }
  if cpu.zf { pc = 0x1200153c; continue; }
  pc = 0x1200146b; continue;
 }
 0x1200146b => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1200153c; continue; }
  pc = 0x12001476; continue;
 }
 0x12001476 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax); cpu.ebx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edi.wrapping_mul(1)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x800u32; cpu.eax = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1200148c; continue; }
  pc = 0x1200148a; continue;
 }
 0x1200148a => {
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x1200148c; continue;
 }
 0x1200148c => {
  { cpu.sub32(cpu.r32(0x120058c0u32), cpu.edi); }
  if (cpu.sf == cpu.of) { pc = 0x120014ea; continue; }
  pc = 0x12001494; continue;
 }
 0x12001494 => {
  { let v: u32 = 0x120057c4u32; cpu.esi = v; }
  pc = 0x12001499; continue;
 }
 0x12001499 => {
  { let v = 0x480u32; cpu.push(v); }
  cpu.push(0x120014a3); f_12001e61(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x120014e4; continue; }
  pc = 0x120014a8; continue;
 }
 0x120014a8 => {
  { let v: u32 = cpu.r32(0x120058c0u32).wrapping_add(0x20u32); cpu.w32(0x120058c0u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x480u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  pc = 0x120014b7; continue;
 }
 0x120014b7 => {
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.cf { pc = 0x120014d7; continue; }
  pc = 0x120014bb; continue;
 }
 0x120014bb => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.eax)) & 0x0u8; cpu.w8(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)) | 0xffffffffu32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)) & 0x0u32; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = 0xau8; cpu.w8(0x5u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x24u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x480u32); cpu.ecx = v; }
  pc = 0x120014b7; continue;
 }
 0x120014d7 => {
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x120058c0u32), cpu.edi); }
  if (cpu.sf != cpu.of) { pc = 0x12001499; continue; }
  pc = 0x120014e2; continue;
 }
 0x120014e2 => {
  pc = 0x120014ea; continue;
 }
 0x120014e4 => {
  { let v: u32 = cpu.r32(0x120058c0u32); cpu.edi = v; }
  pc = 0x120014ea; continue;
 }
 0x120014ea => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1200153c; continue; }
  pc = 0x120014f0; continue;
 }
 0x120014f0 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0xffffffffu32); }
  if cpu.zf { pc = 0x12001532; continue; }
  pc = 0x120014fa; continue;
 }
 0x120014fa => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), 0x1u8); }
  if cpu.zf { pc = 0x12001532; continue; }
  pc = 0x12001500; continue;
 }
 0x12001500 => {
  { cpu.and8((cpu.eax as u8), 0x8u8); }
  if !cpu.zf { pc = 0x1200150f; continue; }
  pc = 0x12001504; continue;
 }
 0x12001504 => {
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x12004030u32); cpu.push(0x1200150b); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12001532; continue; }
  pc = 0x1200150f; continue;
 }
 0x1200150f => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x120057c0u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x4u32.wrapping_add(cpu.eax), v); }
  pc = 0x12001532; continue;
 }
 0x12001532 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)).wrapping_add(0x4u32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.esi, cpu.edi); }
  if (cpu.sf != cpu.of) { pc = 0x120014f0; continue; }
  pc = 0x1200153c; continue;
 }
 0x1200153c => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x1200153e; continue;
 }
 0x1200153e => {
  { let v: u32 = cpu.r32(0x120057c0u32); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.ebx.wrapping_mul(8)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4))), 0xffffffffu32); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.esi = v; }
  if !cpu.zf { pc = 0x1200159d; continue; }
  pc = 0x12001550; continue;
 }
 0x12001550 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v: u8 = 0x81u8; cpu.w8(0x4u32.wrapping_add(cpu.esi), v); }
  if !cpu.zf { pc = 0x1200155d; continue; }
  pc = 0x12001558; continue;
 }
 0x12001558 => {
  { let v = 0xfffffff6u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x12001567; continue;
 }
 0x1200155d => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0xfffffff5u32); cpu.eax = v; }
  pc = 0x12001567; continue;
 }
 0x12001567 => {
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x1200402cu32); cpu.push(0x1200156e); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.sub32(cpu.edi, 0xffffffffu32); }
  if cpu.zf { pc = 0x1200158c; continue; }
  pc = 0x12001575; continue;
 }
 0x12001575 => {
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0x12004030u32); cpu.push(0x1200157c); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1200158c; continue; }
  pc = 0x12001580; continue;
 }
 0x12001580 => {
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x12001592; continue; }
  pc = 0x1200158c; continue;
 }
 0x1200158c => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.esi)) | 0x40u8; cpu.w8(0x4u32.wrapping_add(cpu.esi), v); }
  pc = 0x120015a1; continue;
 }
 0x12001592 => {
  { cpu.sub32(cpu.eax, 0x3u32); }
  if !cpu.zf { pc = 0x120015a1; continue; }
  pc = 0x12001597; continue;
 }
 0x12001597 => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.esi)) | 0x8u8; cpu.w8(0x4u32.wrapping_add(cpu.esi), v); }
  pc = 0x120015a1; continue;
 }
 0x1200159d => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.esi)) | 0x80u8; cpu.w8(0x4u32.wrapping_add(cpu.esi), v); }
  pc = 0x120015a1; continue;
 }
 0x120015a1 => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0x3u32); }
  if (cpu.sf != cpu.of) { pc = 0x1200153e; continue; }
  pc = 0x120015a7; continue;
 }
 0x120015a7 => {
  { let v = cpu.r32(0x120058c0u32); cpu.push(v); }
  let t = cpu.r32(0x12004028u32); cpu.push(0x120015b3); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120015b8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120015b8); }
 let mut pc: u32 = 0x120015b8;
 loop { match pc {
 0x120015b8 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x120057c0u32; cpu.esi = v; }
  pc = 0x120015c0; continue;
 }
 0x120015c0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x120015fd; continue; }
  pc = 0x120015c6; continue;
 }
 0x120015c6 => {
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x480u32); cpu.eax = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if !cpu.cf { pc = 0x120015f2; continue; }
  pc = 0x120015d1; continue;
 }
 0x120015d1 => {
  { let v: u32 = 0xcu32.wrapping_add(cpu.edi); cpu.ebx = v; }
  pc = 0x120015d4; continue;
 }
 0x120015d4 => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)), 0x0u32); }
  if cpu.zf { pc = 0x120015e1; continue; }
  pc = 0x120015da; continue;
 }
 0x120015da => {
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x12004038u32); cpu.push(0x120015e1); cpu.call(t);
  pc = 0x120015e1; continue;
 }
 0x120015e1 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x24u32); cpu.edi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x480u32); cpu.eax = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x24u32); cpu.ebx = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if cpu.cf { pc = 0x120015d4; continue; }
  pc = 0x120015f2; continue;
 }
 0x120015f2 => {
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x120015f9); f_12001e19(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) & 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x120015fd; continue;
 }
 0x120015fd => {
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x120058c0u32); }
  if (cpu.sf != cpu.of) { pc = 0x120015c0; continue; }
  pc = 0x12001608; continue;
 }
 0x12001608 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1200160c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1200160c); }
 let mut pc: u32 = 0x1200160c;
 loop { match pc {
 0x1200160c => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0x120058c8u32), cpu.ebx); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.zf { pc = 0x1200161e; continue; }
  pc = 0x12001619; continue;
 }
 0x12001619 => {
  cpu.push(0x1200161e); f_12002433(cpu);
  pc = 0x1200161e; continue;
 }
 0x1200161e => {
  { let v: u32 = cpu.r32(0x12005364u32); cpu.esi = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x12001626; continue;
 }
 0x12001626 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x1200163e; continue; }
  pc = 0x1200162c; continue;
 }
 0x1200162c => {
  { cpu.sub8((cpu.eax as u8), 0x3du8); }
  if cpu.zf { pc = 0x12001631; continue; }
  pc = 0x12001630; continue;
 }
 0x12001630 => {
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x12001631; continue;
 }
 0x12001631 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x12001637); f_12001fe0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.esi = v; }
  pc = 0x12001626; continue;
 }
 0x1200163e => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.edi.wrapping_mul(4)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1200164b); f_12001e61(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  { let v: u32 = cpu.esi; cpu.w32(0x12005394u32, v); }
  if !cpu.zf { pc = 0x12001660; continue; }
  pc = 0x12001658; continue;
 }
 0x12001658 => {
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x1200165f); f_12001186(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x12001660; continue;
 }
 0x12001660 => {
  { let v: u32 = cpu.r32(0x12005364u32); cpu.edi = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edi)), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x120016a3; continue; }
  pc = 0x1200166a; continue;
 }
 0x1200166a => {
  { let v = cpu.ebp; cpu.push(v); }
  pc = 0x1200166b; continue;
 }
 0x1200166b => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x12001671); f_12001fe0(cpu);
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edi)), 0x3du8); }
  if cpu.zf { pc = 0x1200169c; continue; }
  pc = 0x1200167a; continue;
 }
 0x1200167a => {
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x12001680); f_12001e61(cpu);
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  if !cpu.zf { pc = 0x1200168f; continue; }
  pc = 0x12001687; continue;
 }
 0x12001687 => {
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x1200168e); f_12001186(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1200168f; continue;
 }
 0x1200168f => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x12001697); f_12001ef0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1200169c; continue;
 }
 0x1200169c => {
  { let v: u32 = cpu.edi.wrapping_add(cpu.ebp); cpu.edi = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edi)), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x1200166b; continue; }
  pc = 0x120016a2; continue;
 }
 0x120016a2 => {
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  pc = 0x120016a3; continue;
 }
 0x120016a3 => {
  { let v = cpu.r32(0x12005364u32); cpu.push(v); }
  cpu.push(0x120016ae); f_12001e19(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x12005364u32, v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x120058c4u32, v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120016c5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120016c5); }
 let mut pc: u32 = 0x120016c5;
 loop { match pc {
 0x120016c5 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0x120058c8u32), cpu.ebx); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.zf { pc = 0x120016dc; continue; }
  pc = 0x120016d7; continue;
 }
 0x120016d7 => {
  cpu.push(0x120016dc); f_12002433(cpu);
  pc = 0x120016dc; continue;
 }
 0x120016dc => {
  { let v: u32 = 0x120053b8u32; cpu.esi = v; }
  { let v = 0x104u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x1200403cu32); cpu.push(0x120016ee); cpu.call(t);
  { let v: u32 = cpu.r32(0x120058d8u32); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x120053a4u32, v); }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x12001701; continue; }
  pc = 0x120016ff; continue;
 }
 0x120016ff => {
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x12001701; continue;
 }
 0x12001701 => {
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x12001711); f_1200175e(cpu);
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12001720); f_12001e61(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x18u32); cpu.esp = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if !cpu.zf { pc = 0x12001731; continue; }
  pc = 0x12001729; continue;
 }
 0x12001729 => {
  { let v = 0x8u32; cpu.push(v); }
  cpu.push(0x12001730); f_12001186(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x12001731; continue;
 }
 0x12001731 => {
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x12001747); f_1200175e(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x1200538cu32, v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x12005388u32, v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1200175e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1200175e); }
 let mut pc: u32 = 0x1200175e;
 loop { match pc {
 0x1200175e => {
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
  if cpu.zf { pc = 0x12001788; continue; }
  pc = 0x12001780; continue;
 }
 0x12001780 => {
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x12001788; continue;
 }
 0x12001788 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x22u8); }
  if !cpu.zf { pc = 0x120017d1; continue; }
  pc = 0x1200178d; continue;
 }
 0x1200178d => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8((cpu.edx as u8), 0x22u8); }
  if cpu.zf { pc = 0x120017bf; continue; }
  pc = 0x12001796; continue;
 }
 0x12001796 => {
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x120017bf; continue; }
  pc = 0x1200179a; continue;
 }
 0x1200179a => {
  { let v: u32 = (cpu.edx as u8) as u32; cpu.edx = v; }
  { cpu.and8(cpu.r8(0x120056a1u32.wrapping_add(cpu.edx)), 0x4u8); }
  if cpu.zf { pc = 0x120017b2; continue; }
  pc = 0x120017a6; continue;
 }
 0x120017a6 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x120017b2; continue; }
  pc = 0x120017ac; continue;
 }
 0x120017ac => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x120017b2; continue;
 }
 0x120017b2 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1200178d; continue; }
  pc = 0x120017b8; continue;
 }
 0x120017b8 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x1200178d; continue;
 }
 0x120017bf => {
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x120017c9; continue; }
  pc = 0x120017c5; continue;
 }
 0x120017c5 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) & 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x120017c9; continue;
 }
 0x120017c9 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x22u8); }
  if !cpu.zf { pc = 0x12001814; continue; }
  pc = 0x120017ce; continue;
 }
 0x120017ce => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x12001814; continue;
 }
 0x120017d1 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x120017dc; continue; }
  pc = 0x120017d7; continue;
 }
 0x120017d7 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x120017dc; continue;
 }
 0x120017dc => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = (cpu.edx as u8) as u32; cpu.ebx = v; }
  { cpu.and8(cpu.r8(0x120056a1u32.wrapping_add(cpu.ebx)), 0x4u8); }
  if cpu.zf { pc = 0x120017f7; continue; }
  pc = 0x120017eb; continue;
 }
 0x120017eb => {
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x120017f6; continue; }
  pc = 0x120017f1; continue;
 }
 0x120017f1 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x120017f6; continue;
 }
 0x120017f6 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x120017f7; continue;
 }
 0x120017f7 => {
  { cpu.sub8((cpu.edx as u8), 0x20u8); }
  if cpu.zf { pc = 0x12001805; continue; }
  pc = 0x120017fc; continue;
 }
 0x120017fc => {
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x12001809; continue; }
  pc = 0x12001800; continue;
 }
 0x12001800 => {
  { cpu.sub8((cpu.edx as u8), 0x9u8); }
  if !cpu.zf { pc = 0x120017d1; continue; }
  pc = 0x12001805; continue;
 }
 0x12001805 => {
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if !cpu.zf { pc = 0x1200180c; continue; }
  pc = 0x12001809; continue;
 }
 0x12001809 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  pc = 0x12001814; continue;
 }
 0x1200180c => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x12001814; continue; }
  pc = 0x12001810; continue;
 }
 0x12001810 => {
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.esi)) & 0x0u8; cpu.w8(0xffffffffu32.wrapping_add(cpu.esi), v); }
  pc = 0x12001814; continue;
 }
 0x12001814 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0x18u32.wrapping_add(cpu.ebp), v); }
  pc = 0x12001818; continue;
 }
 0x12001818 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); }
  if cpu.zf { pc = 0x12001901; continue; }
  pc = 0x12001821; continue;
 }
 0x12001821 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), 0x20u8); }
  if cpu.zf { pc = 0x1200182d; continue; }
  pc = 0x12001828; continue;
 }
 0x12001828 => {
  { cpu.sub8((cpu.edx as u8), 0x9u8); }
  if !cpu.zf { pc = 0x12001830; continue; }
  pc = 0x1200182d; continue;
 }
 0x1200182d => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x12001821; continue;
 }
 0x12001830 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); }
  if cpu.zf { pc = 0x12001901; continue; }
  pc = 0x12001839; continue;
 }
 0x12001839 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x12001845; continue; }
  pc = 0x1200183d; continue;
 }
 0x1200183d => {
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x12001845; continue;
 }
 0x12001845 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  pc = 0x1200184a; continue;
 }
 0x1200184a => {
  { let v: u32 = 0x1u32; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x12001853; continue;
 }
 0x12001853 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x5cu8); }
  if !cpu.zf { pc = 0x1200185c; continue; }
  pc = 0x12001858; continue;
 }
 0x12001858 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  pc = 0x12001853; continue;
 }
 0x1200185c => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x22u8); }
  if !cpu.zf { pc = 0x1200188d; continue; }
  pc = 0x12001861; continue;
 }
 0x12001861 => {
  { cpu.and8((cpu.ebx as u8), 0x1u8); }
  if !cpu.zf { pc = 0x1200188b; continue; }
  pc = 0x12001866; continue;
 }
 0x12001866 => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.r32(0x18u32.wrapping_add(cpu.ebp)), cpu.edi); }
  if cpu.zf { pc = 0x1200187a; continue; }
  pc = 0x1200186d; continue;
 }
 0x1200186d => {
  { cpu.sub8(cpu.r8(0x1u32.wrapping_add(cpu.eax)), 0x22u8); }
  { let v: u32 = 0x1u32.wrapping_add(cpu.eax); cpu.edx = v; }
  if !cpu.zf { pc = 0x1200187a; continue; }
  pc = 0x12001876; continue;
 }
 0x12001876 => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  pc = 0x1200187d; continue;
 }
 0x1200187a => {
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1200187d; continue;
 }
 0x1200187d => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { cpu.sub32(cpu.r32(0x18u32.wrapping_add(cpu.ebp)), cpu.edx); }
  { let v: u8 = (cpu.zf) as u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1200188b; continue;
 }
 0x1200188b => {
  { let v: u32 = cpu.shr32(cpu.ebx, 1u32); cpu.ebx = v; }
  pc = 0x1200188d; continue;
 }
 0x1200188d => {
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x120018a2; continue; }
  pc = 0x12001894; continue;
 }
 0x12001894 => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  pc = 0x12001895; continue;
 }
 0x12001895 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1200189d; continue; }
  pc = 0x12001899; continue;
 }
 0x12001899 => {
  { let v: u8 = 0x5cu8; cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x1200189d; continue;
 }
 0x1200189d => {
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  if !cpu.zf { pc = 0x12001895; continue; }
  pc = 0x120018a2; continue;
 }
 0x120018a2 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x120018f2; continue; }
  pc = 0x120018a8; continue;
 }
 0x120018a8 => {
  { cpu.sub32(cpu.r32(0x18u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x120018b8; continue; }
  pc = 0x120018ae; continue;
 }
 0x120018ae => {
  { cpu.sub8((cpu.edx as u8), 0x20u8); }
  if cpu.zf { pc = 0x120018f2; continue; }
  pc = 0x120018b3; continue;
 }
 0x120018b3 => {
  { cpu.sub8((cpu.edx as u8), 0x9u8); }
  if cpu.zf { pc = 0x120018f2; continue; }
  pc = 0x120018b8; continue;
 }
 0x120018b8 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x120018ec; continue; }
  pc = 0x120018be; continue;
 }
 0x120018be => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x120018db; continue; }
  pc = 0x120018c2; continue;
 }
 0x120018c2 => {
  { let v: u32 = (cpu.edx as u8) as u32; cpu.ebx = v; }
  { cpu.and8(cpu.r8(0x120056a1u32.wrapping_add(cpu.ebx)), 0x4u8); }
  if cpu.zf { pc = 0x120018d4; continue; }
  pc = 0x120018ce; continue;
 }
 0x120018ce => {
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x120018d4; continue;
 }
 0x120018d4 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x120018ea; continue;
 }
 0x120018db => {
  { let v: u32 = (cpu.edx as u8) as u32; cpu.edx = v; }
  { cpu.and8(cpu.r8(0x120056a1u32.wrapping_add(cpu.edx)), 0x4u8); }
  if cpu.zf { pc = 0x120018ea; continue; }
  pc = 0x120018e7; continue;
 }
 0x120018e7 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x120018ea; continue;
 }
 0x120018ea => {
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x120018ec; continue;
 }
 0x120018ec => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x1200184a; continue;
 }
 0x120018f2 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x120018fa; continue; }
  pc = 0x120018f6; continue;
 }
 0x120018f6 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) & 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x120018fa; continue;
 }
 0x120018fa => {
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x12001818; continue;
 }
 0x12001901 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x12001908; continue; }
  pc = 0x12001905; continue;
 }
 0x12001905 => {
  { let v: u32 = cpu.and32(cpu.r32(0x0u32.wrapping_add(cpu.edi)), 0x0u32); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x12001908; continue;
 }
 0x12001908 => {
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
pub fn f_12001912(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12001912); }
 let mut pc: u32 = 0x12001912;
 loop { match pc {
 0x12001912 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x120054bcu32); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x12004050u32); cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if !cpu.zf { pc = 0x12001960; continue; }
  pc = 0x1200192d; continue;
 }
 0x1200192d => {
  let t = cpu.ebp; cpu.push(0x1200192f); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x12001941; continue; }
  pc = 0x12001935; continue;
 }
 0x12001935 => {
  { let v: u32 = 0x1u32; cpu.w32(0x120054bcu32, v); }
  pc = 0x12001969; continue;
 }
 0x12001941 => {
  let t = cpu.r32(0x1200404cu32); cpu.push(0x12001947); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x12001a3b; continue; }
  pc = 0x12001951; continue;
 }
 0x12001951 => {
  { let v: u32 = 0x2u32; cpu.w32(0x120054bcu32, v); }
  pc = 0x120019ef; continue;
 }
 0x12001960 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x120019ea; continue; }
  pc = 0x12001969; continue;
 }
 0x12001969 => {
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if !cpu.zf { pc = 0x12001979; continue; }
  pc = 0x1200196d; continue;
 }
 0x1200196d => {
  let t = cpu.ebp; cpu.push(0x1200196f); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x12001a3b; continue; }
  pc = 0x12001979; continue;
 }
 0x12001979 => {
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.esi)), (cpu.ebx as u16)); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  if cpu.zf { pc = 0x1200198e; continue; }
  pc = 0x12001980; continue;
 }
 0x12001980 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.eax)), (cpu.ebx as u16)); }
  if !cpu.zf { pc = 0x12001980; continue; }
  pc = 0x12001987; continue;
 }
 0x12001987 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.eax)), (cpu.ebx as u16)); }
  if !cpu.zf { pc = 0x12001980; continue; }
  pc = 0x1200198e; continue;
 }
 0x1200198e => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x12004048u32); cpu.edi = v; }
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
  let t = cpu.edi; cpu.push(0x120019a7); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { cpu.sub32(cpu.ebp, cpu.ebx); }
  if cpu.zf { pc = 0x120019df; continue; }
  pc = 0x120019ad; continue;
 }
 0x120019ad => {
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x120019b3); f_12001e61(cpu);
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x120019df; continue; }
  pc = 0x120019bc; continue;
 }
 0x120019bc => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x120019c9); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x120019db; continue; }
  pc = 0x120019cd; continue;
 }
 0x120019cd => {
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x120019d6); f_12001e19(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x120019db; continue;
 }
 0x120019db => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  pc = 0x120019df; continue;
 }
 0x120019df => {
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x12004044u32); cpu.push(0x120019e6); cpu.call(t);
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  pc = 0x12001a3d; continue;
 }
 0x120019ea => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x12001a3b; continue; }
  pc = 0x120019ef; continue;
 }
 0x120019ef => {
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if !cpu.zf { pc = 0x120019ff; continue; }
  pc = 0x120019f3; continue;
 }
 0x120019f3 => {
  let t = cpu.r32(0x1200404cu32); cpu.push(0x120019f9); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x12001a3b; continue; }
  pc = 0x120019ff; continue;
 }
 0x120019ff => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edi)), (cpu.ebx as u8)); }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  if cpu.zf { pc = 0x12001a0f; continue; }
  pc = 0x12001a05; continue;
 }
 0x12001a05 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x12001a05; continue; }
  pc = 0x12001a0a; continue;
 }
 0x12001a0a => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x12001a05; continue; }
  pc = 0x12001a0f; continue;
 }
 0x12001a0f => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edi); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x12001a1a); f_12001e61(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if !cpu.zf { pc = 0x12001a25; continue; }
  pc = 0x12001a21; continue;
 }
 0x12001a21 => {
  { let v: u32 = cpu.xor32(cpu.esi, cpu.esi); cpu.esi = v; }
  pc = 0x12001a30; continue;
 }
 0x12001a25 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x12001a2d); f_12002450(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  pc = 0x12001a30; continue;
 }
 0x12001a30 => {
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0x12004040u32); cpu.push(0x12001a37); cpu.call(t);
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x12001a3d; continue;
 }
 0x12001a3b => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x12001a3d; continue;
 }
 0x12001a3d => {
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
pub fn f_12001a44(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12001a44); }
 let mut pc: u32 = 0x12001a44;
 loop { match pc {
 0x12001a44 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esp)), cpu.eax); }
  { let v = 0x1000u32; cpu.push(v); }
  { let v: u8 = (cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x12004000u32); cpu.push(0x12001a5b); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.eax; cpu.w32(0x120057a8u32, v); }
  if cpu.zf { pc = 0x12001a79; continue; }
  pc = 0x12001a64; continue;
 }
 0x12001a64 => {
  cpu.push(0x12001a69); f_12002785(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x12001a7c; continue; }
  pc = 0x12001a6d; continue;
 }
 0x12001a6d => {
  { let v = cpu.r32(0x120057a8u32); cpu.push(v); }
  let t = cpu.r32(0x12004054u32); cpu.push(0x12001a79); cpu.call(t);
  pc = 0x12001a79; continue;
 }
 0x12001a79 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12001a7c => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12001a80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12001a80); }
 let mut pc: u32 = 0x12001a80;
 loop { match pc {
 0x12001a80 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0x12005578u32), cpu.ebx); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x12004060u32); cpu.ebp = v; }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x12001ad6; continue; }
  pc = 0x12001a92; continue;
 }
 0x12001a92 => {
  { let v: u32 = cpu.r32(0x1200557cu32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1200405cu32); cpu.edi = v; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.eax); cpu.esi = v; }
  pc = 0x12001aa2; continue;
 }
 0x12001aa2 => {
  { let v = 0x4000u32; cpu.push(v); }
  { let v = 0x100000u32; cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.push(v); }
  let t = cpu.edi; cpu.push(0x12001ab0); cpu.call(t);
  { let v = 0x8000u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.push(v); }
  let t = cpu.edi; cpu.push(0x12001abb); cpu.call(t);
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x120057a8u32); cpu.push(v); }
  let t = cpu.ebp; cpu.push(0x12001ac8); cpu.call(t);
  { let v: u32 = cpu.esi.wrapping_add(0x14u32); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.r32(0x12005578u32)); }
  if (cpu.sf != cpu.of) { pc = 0x12001aa2; continue; }
  pc = 0x12001ad4; continue;
 }
 0x12001ad4 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x12001ad6; continue;
 }
 0x12001ad6 => {
  { let v = cpu.r32(0x1200557cu32); cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x120057a8u32); cpu.push(v); }
  let t = cpu.ebp; cpu.push(0x12001ae6); cpu.call(t);
  { let v = cpu.r32(0x120057a8u32); cpu.push(v); }
  let t = cpu.r32(0x12004054u32); cpu.push(0x12001af2); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12001af5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12001af5); }
 let mut pc: u32 = 0x12001af5;
 loop { match pc {
 0x12001af5 => {
  { let v: u32 = cpu.r32(0x1200536cu32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if cpu.zf { pc = 0x12001b0c; continue; }
  pc = 0x12001aff; continue;
 }
 0x12001aff => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x12001b2d; continue; }
  pc = 0x12001b03; continue;
 }
 0x12001b03 => {
  { cpu.sub32(cpu.r32(0x12005370u32), 0x1u32); }
  if !cpu.zf { pc = 0x12001b2d; continue; }
  pc = 0x12001b0c; continue;
 }
 0x12001b0c => {
  { let v = 0xfcu32; cpu.push(v); }
  cpu.push(0x12001b16); f_12001b2e(cpu);
  { let v: u32 = cpu.r32(0x120054c0u32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12001b22; continue; }
  pc = 0x12001b20; continue;
 }
 0x12001b20 => {
  let t = cpu.eax; cpu.push(0x12001b22); cpu.call(t);
  pc = 0x12001b22; continue;
 }
 0x12001b22 => {
  { let v = 0xffu32; cpu.push(v); }
  cpu.push(0x12001b2c); f_12001b2e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x12001b2d; continue;
 }
 0x12001b2d => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12001b2e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12001b2e); }
 let mut pc: u32 = 0x12001b2e;
 loop { match pc {
 0x12001b2e => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x1a4u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = 0x12005060u32; cpu.eax = v; }
  pc = 0x12001b41; continue;
 }
 0x12001b41 => {
  { cpu.sub32(cpu.edx, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x12001b50; continue; }
  pc = 0x12001b45; continue;
 }
 0x12001b45 => {
  { let v: u32 = cpu.eax.wrapping_add(0x8u32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, 0x120050f0u32); }
  if (cpu.sf != cpu.of) { pc = 0x12001b41; continue; }
  pc = 0x12001b50; continue;
 }
 0x12001b50 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 3u32); cpu.esi = v; }
  { cpu.sub32(cpu.edx, cpu.r32(0x12005060u32.wrapping_add(cpu.esi))); }
  if !cpu.zf { pc = 0x12001c7e; continue; }
  pc = 0x12001b62; continue;
 }
 0x12001b62 => {
  { let v: u32 = cpu.r32(0x1200536cu32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if cpu.zf { pc = 0x12001c58; continue; }
  pc = 0x12001b70; continue;
 }
 0x12001b70 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x12001b81; continue; }
  pc = 0x12001b74; continue;
 }
 0x12001b74 => {
  { cpu.sub32(cpu.r32(0x12005370u32), 0x1u32); }
  if cpu.zf { pc = 0x12001c58; continue; }
  pc = 0x12001b81; continue;
 }
 0x12001b81 => {
  { cpu.sub32(cpu.edx, 0xfcu32); }
  if cpu.zf { pc = 0x12001c7e; continue; }
  pc = 0x12001b8d; continue;
 }
 0x12001b8d => {
  { let v: u32 = 0xfffffe5cu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  let t = cpu.r32(0x1200403cu32); cpu.push(0x12001ba1); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x12001bb8; continue; }
  pc = 0x12001ba5; continue;
 }
 0x12001ba5 => {
  { let v: u32 = 0xfffffe5cu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x12004388u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12001bb6); f_12001ef0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x12001bb8; continue;
 }
 0x12001bb8 => {
  { let v: u32 = 0xfffffe5cu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffe5cu32.wrapping_add(cpu.ebp); cpu.edi = v; }
  cpu.push(0x12001bcb); f_12001fe0(cpu);
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, 0x3cu32); }
  if (cpu.cf || cpu.zf) { pc = 0x12001bfb; continue; }
  pc = 0x12001bd2; continue;
 }
 0x12001bd2 => {
  { let v: u32 = 0xfffffe5cu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12001bde); f_12001fe0(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = 0xfffffe5cu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(0x3bu32); cpu.eax = v; }
  { let v = 0x3u32; cpu.push(v); }
  { let v: u32 = cpu.edi.wrapping_add(cpu.eax); cpu.edi = v; }
  { let v = 0x12004384u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x12001bf8); f_12003060(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x12001bfb; continue;
 }
 0x12001bfb => {
  { let v: u32 = 0xffffff60u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x12004368u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12001c0c); f_12001ef0(cpu);
  { let v: u32 = 0xffffff60u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12001c19); f_12001f00(cpu);
  { let v: u32 = 0xffffff60u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x12004364u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12001c2a); f_12001f00(cpu);
  { let v = cpu.r32(0x12005064u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v: u32 = 0xffffff60u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12001c3c); f_12001f00(cpu);
  { let v = 0x12010u32; cpu.push(v); }
  { let v: u32 = 0xffffff60u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x1200433cu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12001c52); f_12002fce(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x12001c7e; continue;
 }
 0x12001c58 => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = 0x12005064u32.wrapping_add(cpu.esi); cpu.esi = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x12001c6b); f_12001fe0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = 0xfffffff4u32; cpu.push(v); }
  let t = cpu.r32(0x1200402cu32); cpu.push(0x12001c77); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x12004064u32); cpu.push(0x12001c7e); cpu.call(t);
  pc = 0x12001c7e; continue;
 }
 0x12001c7e => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12001c81(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12001c81); }
 let mut pc: u32 = 0x12001c81;
 loop { match pc {
 0x12001c81 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x12004068u32); cpu.esi = v; }
  { let v = cpu.r32(0x12005134u32); cpu.push(v); }
  let t = cpu.esi; cpu.push(0x12001c90); cpu.call(t);
  { let v = cpu.r32(0x12005124u32); cpu.push(v); }
  let t = cpu.esi; cpu.push(0x12001c98); cpu.call(t);
  { let v = cpu.r32(0x12005114u32); cpu.push(v); }
  let t = cpu.esi; cpu.push(0x12001ca0); cpu.call(t);
  { let v = cpu.r32(0x120050f4u32); cpu.push(v); }
  let t = cpu.esi; cpu.push(0x12001ca8); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12001caa(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12001caa); }
 let mut pc: u32 = 0x12001caa;
 loop { match pc {
 0x12001caa => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x12004038u32); cpu.edi = v; }
  { let v: u32 = 0x120050f0u32; cpu.esi = v; }
  pc = 0x12001cb7; continue;
 }
 0x12001cb7 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12001ce8; continue; }
  pc = 0x12001cbd; continue;
 }
 0x12001cbd => {
  { cpu.sub32(cpu.esi, 0x12005134u32); }
  if cpu.zf { pc = 0x12001ce8; continue; }
  pc = 0x12001cc5; continue;
 }
 0x12001cc5 => {
  { cpu.sub32(cpu.esi, 0x12005124u32); }
  if cpu.zf { pc = 0x12001ce8; continue; }
  pc = 0x12001ccd; continue;
 }
 0x12001ccd => {
  { cpu.sub32(cpu.esi, 0x12005114u32); }
  if cpu.zf { pc = 0x12001ce8; continue; }
  pc = 0x12001cd5; continue;
 }
 0x12001cd5 => {
  { cpu.sub32(cpu.esi, 0x120050f4u32); }
  if cpu.zf { pc = 0x12001ce8; continue; }
  pc = 0x12001cdd; continue;
 }
 0x12001cdd => {
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x12001ce0); cpu.call(t);
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x12001ce7); f_12001e19(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x12001ce8; continue;
 }
 0x12001ce8 => {
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x120051b0u32); }
  if (cpu.sf != cpu.of) { pc = 0x12001cb7; continue; }
  pc = 0x12001cf3; continue;
 }
 0x12001cf3 => {
  { let v = cpu.r32(0x12005114u32); cpu.push(v); }
  let t = cpu.edi; cpu.push(0x12001cfb); cpu.call(t);
  { let v = cpu.r32(0x12005124u32); cpu.push(v); }
  let t = cpu.edi; cpu.push(0x12001d03); cpu.call(t);
  { let v = cpu.r32(0x12005134u32); cpu.push(v); }
  let t = cpu.edi; cpu.push(0x12001d0b); cpu.call(t);
  { let v = cpu.r32(0x120050f4u32); cpu.push(v); }
  let t = cpu.edi; cpu.push(0x12001d13); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12001d16(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12001d16); }
 let mut pc: u32 = 0x12001d16;
 loop { match pc {
 0x12001d16 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.sub32(cpu.r32(0x120050f0u32.wrapping_add(cpu.eax.wrapping_mul(4))), 0x0u32); }
  { let v: u32 = 0x120050f0u32.wrapping_add(cpu.eax.wrapping_mul(4)); cpu.esi = v; }
  if !cpu.zf { pc = 0x12001d6c; continue; }
  pc = 0x12001d2e; continue;
 }
 0x12001d2e => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x18u32; cpu.push(v); }
  cpu.push(0x12001d36); f_12001e61(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { pc = 0x12001d45; continue; }
  pc = 0x12001d3d; continue;
 }
 0x12001d3d => {
  { let v = 0x11u32; cpu.push(v); }
  cpu.push(0x12001d44); f_12001186(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x12001d45; continue;
 }
 0x12001d45 => {
  { let v = 0x11u32; cpu.push(v); }
  cpu.push(0x12001d4c); f_12001d16(cpu);
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), 0x0u32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.zf { pc = 0x12001d5d; continue; }
  pc = 0x12001d53; continue;
 }
 0x12001d53 => {
  let t = cpu.r32(0x12004068u32); cpu.push(0x12001d59); cpu.call(t);
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x12001d63; continue;
 }
 0x12001d5d => {
  cpu.push(0x12001d62); f_12001e19(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x12001d63; continue;
 }
 0x12001d63 => {
  { let v = 0x11u32; cpu.push(v); }
  cpu.push(0x12001d6a); f_12001d77(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x12001d6c; continue;
 }
 0x12001d6c => {
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.push(v); }
  let t = cpu.r32(0x1200406cu32); cpu.push(0x12001d74); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12001d77(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12001d77); }
 let mut pc: u32 = 0x12001d77;
 loop { match pc {
 0x12001d77 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.r32(0x120050f0u32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.push(v); }
  let t = cpu.r32(0x12004070u32); cpu.push(0x12001d8a); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12001d8c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12001d8c); }
 let mut pc: u32 = 0x12001d8c;
 loop { match pc {
 0x12001d8c => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.imul2_32(cpu.esi, cpu.r32(0x14u32.wrapping_add(cpu.esp))); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0xffffffe0u32); }
  { let v: u32 = cpu.esi; cpu.ebx = v; }
  if (!cpu.cf && !cpu.zf) { pc = 0x12001dac; continue; }
  pc = 0x12001d9f; continue;
 }
 0x12001d9f => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x12001da6; continue; }
  pc = 0x12001da3; continue;
 }
 0x12001da3 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x12001da6; continue;
 }
 0x12001da6 => {
  { let v: u32 = cpu.esi.wrapping_add(0xfu32); cpu.esi = v; }
  { let v: u32 = cpu.esi & 0xfffffff0u32; cpu.esi = v; }
  pc = 0x12001dac; continue;
 }
 0x12001dac => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.esi, 0xffffffe0u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x12001ded; continue; }
  pc = 0x12001db3; continue;
 }
 0x12001db3 => {
  { cpu.sub32(cpu.ebx, cpu.r32(0x12005340u32)); }
  if (!cpu.cf && !cpu.zf) { pc = 0x12001dd8; continue; }
  pc = 0x12001dbb; continue;
 }
 0x12001dbb => {
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x12001dc2); f_12001d16(cpu);
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x12001dc8); f_12002b19(cpu);
  { let v = 0x9u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  cpu.push(0x12001dd1); f_12001d77(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { pc = 0x12001e03; continue; }
  pc = 0x12001dd8; continue;
 }
 0x12001dd8 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x8u32; cpu.push(v); }
  { let v = cpu.r32(0x120057a8u32); cpu.push(v); }
  let t = cpu.r32(0x12004074u32); cpu.push(0x12001de7); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { pc = 0x12001e0f; continue; }
  pc = 0x12001ded; continue;
 }
 0x12001ded => {
  { cpu.sub32(cpu.r32(0x1200553cu32), 0x0u32); }
  if cpu.zf { pc = 0x12001e0f; continue; }
  pc = 0x12001df6; continue;
 }
 0x12001df6 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x12001dfc); f_120031b8(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x12001e15; continue; }
  pc = 0x12001e01; continue;
 }
 0x12001e01 => {
  pc = 0x12001dac; continue;
 }
 0x12001e03 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x12001e0c); f_12003160(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  pc = 0x12001e0f; continue;
 }
 0x12001e0f => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x12001e11; continue;
 }
 0x12001e11 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12001e15 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x12001e11; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12001e19(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12001e19); }
 let mut pc: u32 = 0x12001e19;
 loop { match pc {
 0x12001e19 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x12001e5f; continue; }
  pc = 0x12001e22; continue;
 }
 0x12001e22 => {
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x12001e29); f_12001d16(cpu);
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x12001e2f); f_120027c3(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x12001e48; continue; }
  pc = 0x12001e35; continue;
 }
 0x12001e35 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12001e3c); f_120027ee(cpu);
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x12001e43); f_12001d77(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12001e48 => {
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x12001e4f); f_12001d77(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x120057a8u32); cpu.push(v); }
  let t = cpu.r32(0x12004060u32); cpu.push(0x12001e5f); cpu.call(t);
  pc = 0x12001e5f; continue;
 }
 0x12001e5f => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12001e61(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12001e61); }
 let mut pc: u32 = 0x12001e61;
 loop { match pc {
 0x12001e61 => {
  { let v = cpu.r32(0x1200553cu32); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x12001e70); f_12001e73(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12001e73(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12001e73); }
 let mut pc: u32 = 0x12001e73;
 loop { match pc {
 0x12001e73 => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.esp)), 0xffffffe0u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x12001e9c; continue; }
  pc = 0x12001e7a; continue;
 }
 0x12001e7a => {
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x12001e83); f_12001e9f(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x12001e9e; continue; }
  pc = 0x12001e88; continue;
 }
 0x12001e88 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esp)), cpu.eax); }
  if cpu.zf { pc = 0x12001e9e; continue; }
  pc = 0x12001e8e; continue;
 }
 0x12001e8e => {
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x12001e97); f_120031b8(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x12001e7a; continue; }
  pc = 0x12001e9c; continue;
 }
 0x12001e9c => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x12001e9e; continue;
 }
 0x12001e9e => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12001e9f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12001e9f); }
 let mut pc: u32 = 0x12001e9f;
 loop { match pc {
 0x12001e9f => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.r32(0x12005340u32)); }
  { let v = cpu.edi; cpu.push(v); }
  if (!cpu.cf && !cpu.zf) { pc = 0x12001ece; continue; }
  pc = 0x12001ead; continue;
 }
 0x12001ead => {
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x12001eb4); f_12001d16(cpu);
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x12001eba); f_12002b19(cpu);
  { let v = 0x9u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  cpu.push(0x12001ec3); f_12001d77(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x12001ece; continue; }
  pc = 0x12001eca; continue;
 }
 0x12001eca => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x12001eea; continue;
 }
 0x12001ece => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x12001ed5; continue; }
  pc = 0x12001ed2; continue;
 }
 0x12001ed2 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x12001ed5; continue;
 }
 0x12001ed5 => {
  { let v: u32 = cpu.esi.wrapping_add(0xfu32); cpu.esi = v; }
  { let v: u32 = cpu.and32(cpu.esi, 0xfffffff0u32); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x120057a8u32); cpu.push(v); }
  let t = cpu.r32(0x12004074u32); cpu.push(0x12001eea); cpu.call(t);
  pc = 0x12001eea; continue;
 }
 0x12001eea => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12001ef0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12001ef0); }
 let mut pc: u32 = 0x12001ef0;
 loop { match pc {
 0x12001ef0 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  pc = 0x12001f61; continue;
 }
 0x12001f61 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, 0x3u32); }
  if cpu.zf { pc = 0x12001f86; continue; }
  pc = 0x12001f6d; continue;
 }
 0x12001f6d => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x12001fd8; continue; }
  pc = 0x12001f74; continue;
 }
 0x12001f74 => {
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.and32(cpu.ecx, 0x3u32); }
  if !cpu.zf { pc = 0x12001f6d; continue; }
  pc = 0x12001f7f; continue;
 }
 0x12001f7f => {
  pc = 0x12001f86; continue;
 }
 0x12001f81 => {
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  pc = 0x12001f86; continue;
 }
 0x12001f86 => {
  { let v: u32 = 0x7efefeffu32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax ^ cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  { cpu.and32(cpu.eax, 0x81010100u32); }
  if cpu.zf { pc = 0x12001f81; continue; }
  pc = 0x12001fa0; continue;
 }
 0x12001fa0 => {
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x12001fd8; continue; }
  pc = 0x12001fa4; continue;
 }
 0x12001fa4 => {
  { cpu.and8(((cpu.edx >> 8) as u8), ((cpu.edx >> 8) as u8)); }
  if cpu.zf { pc = 0x12001fcf; continue; }
  pc = 0x12001fa8; continue;
 }
 0x12001fa8 => {
  { cpu.and32(cpu.edx, 0xff0000u32); }
  if cpu.zf { pc = 0x12001fc2; continue; }
  pc = 0x12001fb0; continue;
 }
 0x12001fb0 => {
  { cpu.and32(cpu.edx, 0xff000000u32); }
  if cpu.zf { pc = 0x12001fba; continue; }
  pc = 0x12001fb8; continue;
 }
 0x12001fb8 => {
  pc = 0x12001f81; continue;
 }
 0x12001fba => {
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12001fc2 => {
  { let v: u16 = (cpu.edx as u16); cpu.w16(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12001fcf => {
  { let v: u16 = (cpu.edx as u16); cpu.w16(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12001fd8 => {
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12001f00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12001f00); }
 let mut pc: u32 = 0x12001f00;
 loop { match pc {
 0x12001f00 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.and32(cpu.ecx, 0x3u32); }
  if cpu.zf { pc = 0x12001f1c; continue; }
  pc = 0x12001f0d; continue;
 }
 0x12001f0d => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x12001f4f; continue; }
  pc = 0x12001f14; continue;
 }
 0x12001f14 => {
  { cpu.and32(cpu.ecx, 0x3u32); }
  if !cpu.zf { pc = 0x12001f0d; continue; }
  pc = 0x12001f1c; continue;
 }
 0x12001f1c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = 0x7efefeffu32; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax ^ cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  { cpu.and32(cpu.eax, 0x81010100u32); }
  if cpu.zf { pc = 0x12001f1c; continue; }
  pc = 0x12001f34; continue;
 }
 0x12001f34 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x12001f5e; continue; }
  pc = 0x12001f3b; continue;
 }
 0x12001f3b => {
  { cpu.and8(((cpu.eax >> 8) as u8), ((cpu.eax >> 8) as u8)); }
  if cpu.zf { pc = 0x12001f59; continue; }
  pc = 0x12001f3f; continue;
 }
 0x12001f3f => {
  { cpu.and32(cpu.eax, 0xff0000u32); }
  if cpu.zf { pc = 0x12001f54; continue; }
  pc = 0x12001f46; continue;
 }
 0x12001f46 => {
  { cpu.and32(cpu.eax, 0xff000000u32); }
  if cpu.zf { pc = 0x12001f4f; continue; }
  pc = 0x12001f4d; continue;
 }
 0x12001f4d => {
  pc = 0x12001f1c; continue;
 }
 0x12001f4f => {
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.ecx); cpu.edi = v; }
  pc = 0x12001f61; continue;
 }
 0x12001f54 => {
  { let v: u32 = 0xfffffffeu32.wrapping_add(cpu.ecx); cpu.edi = v; }
  pc = 0x12001f61; continue;
 }
 0x12001f59 => {
  { let v: u32 = 0xfffffffdu32.wrapping_add(cpu.ecx); cpu.edi = v; }
  pc = 0x12001f61; continue;
 }
 0x12001f5e => {
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ecx); cpu.edi = v; }
  pc = 0x12001f61; continue;
 }
 0x12001f61 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, 0x3u32); }
  if cpu.zf { pc = 0x12001f86; continue; }
  pc = 0x12001f6d; continue;
 }
 0x12001f6d => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x12001fd8; continue; }
  pc = 0x12001f74; continue;
 }
 0x12001f74 => {
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.and32(cpu.ecx, 0x3u32); }
  if !cpu.zf { pc = 0x12001f6d; continue; }
  pc = 0x12001f7f; continue;
 }
 0x12001f7f => {
  pc = 0x12001f86; continue;
 }
 0x12001f81 => {
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  pc = 0x12001f86; continue;
 }
 0x12001f86 => {
  { let v: u32 = 0x7efefeffu32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax ^ cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  { cpu.and32(cpu.eax, 0x81010100u32); }
  if cpu.zf { pc = 0x12001f81; continue; }
  pc = 0x12001fa0; continue;
 }
 0x12001fa0 => {
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x12001fd8; continue; }
  pc = 0x12001fa4; continue;
 }
 0x12001fa4 => {
  { cpu.and8(((cpu.edx >> 8) as u8), ((cpu.edx >> 8) as u8)); }
  if cpu.zf { pc = 0x12001fcf; continue; }
  pc = 0x12001fa8; continue;
 }
 0x12001fa8 => {
  { cpu.and32(cpu.edx, 0xff0000u32); }
  if cpu.zf { pc = 0x12001fc2; continue; }
  pc = 0x12001fb0; continue;
 }
 0x12001fb0 => {
  { cpu.and32(cpu.edx, 0xff000000u32); }
  if cpu.zf { pc = 0x12001fba; continue; }
  pc = 0x12001fb8; continue;
 }
 0x12001fb8 => {
  pc = 0x12001f81; continue;
 }
 0x12001fba => {
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12001fc2 => {
  { let v: u16 = (cpu.edx as u16); cpu.w16(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12001fcf => {
  { let v: u16 = (cpu.edx as u16); cpu.w16(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12001fd8 => {
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12001fe0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12001fe0); }
 let mut pc: u32 = 0x12001fe0;
 loop { match pc {
 0x12001fe0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, 0x3u32); }
  if cpu.zf { pc = 0x12002000; continue; }
  pc = 0x12001fec; continue;
 }
 0x12001fec => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x12002033; continue; }
  pc = 0x12001ff3; continue;
 }
 0x12001ff3 => {
  { cpu.and32(cpu.ecx, 0x3u32); }
  if !cpu.zf { pc = 0x12001fec; continue; }
  pc = 0x12001ffb; continue;
 }
 0x12001ffb => {
  { let v: u32 = cpu.eax.wrapping_add(0x0u32); cpu.eax = v; }
  pc = 0x12002000; continue;
 }
 0x12002000 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = 0x7efefeffu32; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax ^ cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  { cpu.and32(cpu.eax, 0x81010100u32); }
  if cpu.zf { pc = 0x12002000; continue; }
  pc = 0x12002018; continue;
 }
 0x12002018 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x12002051; continue; }
  pc = 0x1200201f; continue;
 }
 0x1200201f => {
  { cpu.and8(((cpu.eax >> 8) as u8), ((cpu.eax >> 8) as u8)); }
  if cpu.zf { pc = 0x12002047; continue; }
  pc = 0x12002023; continue;
 }
 0x12002023 => {
  { cpu.and32(cpu.eax, 0xff0000u32); }
  if cpu.zf { pc = 0x1200203d; continue; }
  pc = 0x1200202a; continue;
 }
 0x1200202a => {
  { cpu.and32(cpu.eax, 0xff000000u32); }
  if cpu.zf { pc = 0x12002033; continue; }
  pc = 0x12002031; continue;
 }
 0x12002031 => {
  pc = 0x12002000; continue;
 }
 0x12002033 => {
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.ecx); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1200203d => {
  { let v: u32 = 0xfffffffeu32.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.ecx); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12002047 => {
  { let v: u32 = 0xfffffffdu32.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.ecx); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12002051 => {
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.ecx); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1200205b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1200205b); }
 let mut pc: u32 = 0x1200205b;
 loop { match pc {
 0x1200205b => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x19u32; cpu.push(v); }
  cpu.push(0x1200206b); f_12001d16(cpu);
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x12002073); f_12002208(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub32(cpu.ebx, cpu.r32(0x12005580u32)); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x12002089; continue; }
  pc = 0x12002082; continue;
 }
 0x12002082 => {
  { let v: u32 = cpu.xor32(cpu.esi, cpu.esi); cpu.esi = v; }
  pc = 0x120021f9; continue;
 }
 0x12002089 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x120021e7; continue; }
  pc = 0x12002091; continue;
 }
 0x12002091 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = 0x12005248u32; cpu.eax = v; }
  pc = 0x12002098; continue;
 }
 0x12002098 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), cpu.ebx); }
  if cpu.zf { pc = 0x12002110; continue; }
  pc = 0x1200209c; continue;
 }
 0x1200209c => {
  { let v: u32 = cpu.eax.wrapping_add(0x30u32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { cpu.sub32(cpu.eax, 0x12005338u32); }
  if (cpu.sf != cpu.of) { pc = 0x12002098; continue; }
  pc = 0x120020a7; continue;
 }
 0x120020a7 => {
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x12004078u32); cpu.push(0x120020b2); cpu.call(t);
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if !cpu.zf { pc = 0x120021de; continue; }
  pc = 0x120020bd; continue;
 }
 0x120020bd => {
  { let v = 0x40u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x120057a4u32) & 0x0u32; cpu.w32(0x120057a4u32, v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x120056a0u32; cpu.edi = v; }
  { cpu.sub32(cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)), cpu.esi); }
  { cpu.stos(4, true); }
  { cpu.stos(1, false); }
  { let v: u32 = cpu.ebx; cpu.w32(0x12005580u32, v); }
  if (cpu.cf || cpu.zf) { pc = 0x120021cb; continue; }
  pc = 0x120020e0; continue;
 }
 0x120020e0 => {
  { cpu.sub8(cpu.r8(0xffffffeeu32.wrapping_add(cpu.ebp)), 0x0u8); }
  if cpu.zf { pc = 0x120021a6; continue; }
  pc = 0x120020ea; continue;
 }
 0x120020ea => {
  { let v: u32 = 0xffffffefu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x120020ed; continue;
 }
 0x120020ed => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x120021a6; continue; }
  pc = 0x120020f7; continue;
 }
 0x120020f7 => {
  { let v: u32 = cpu.r8(0xffffffffu32.wrapping_add(cpu.ecx)) as u32; cpu.eax = v; }
  { let v: u32 = (cpu.edx as u8) as u32; cpu.edx = v; }
  pc = 0x120020fe; continue;
 }
 0x120020fe => {
  { cpu.sub32(cpu.eax, cpu.edx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1200219a; continue; }
  pc = 0x12002106; continue;
 }
 0x12002106 => {
  { let v: u8 = cpu.r8(0x120056a1u32.wrapping_add(cpu.eax)) | 0x4u8; cpu.w8(0x120056a1u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x120020fe; continue;
 }
 0x12002110 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = 0x40u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x120056a0u32; cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.edx.wrapping_mul(2)); cpu.esi = v; }
  { cpu.stos(4, true); }
  { let v: u32 = cpu.shl32(cpu.esi, 4u32); cpu.esi = v; }
  { cpu.stos(1, false); }
  { let v: u32 = 0x12005258u32.wrapping_add(cpu.esi); cpu.ebx = v; }
  pc = 0x1200212d; continue;
 }
 0x1200212d => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ebx)), 0x0u8); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  if cpu.zf { pc = 0x12002160; continue; }
  pc = 0x12002134; continue;
 }
 0x12002134 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.ecx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x12002160; continue; }
  pc = 0x1200213b; continue;
 }
 0x1200213b => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)) as u32; cpu.eax = v; }
  { let v: u32 = (cpu.edx as u8) as u32; cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if (!cpu.cf && !cpu.zf) { pc = 0x12002159; continue; }
  pc = 0x12002145; continue;
 }
 0x12002145 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x12005240u32.wrapping_add(cpu.edx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  pc = 0x1200214e; continue;
 }
 0x1200214e => {
  { let v: u8 = cpu.r8(0x120056a1u32.wrapping_add(cpu.eax)) | (cpu.edx as u8); cpu.w8(0x120056a1u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if (cpu.cf || cpu.zf) { pc = 0x1200214e; continue; }
  pc = 0x12002159; continue;
 }
 0x12002159 => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), 0x0u8); }
  if !cpu.zf { pc = 0x12002134; continue; }
  pc = 0x12002160; continue;
 }
 0x12002160 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx.wrapping_add(0x8u32); cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x4u32); }
  if cpu.cf { pc = 0x1200212d; continue; }
  pc = 0x1200216c; continue;
 }
 0x1200216c => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x1200559cu32, v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x12005580u32, v); }
  cpu.push(0x12002184); f_12002252(cpu);
  { let v: u32 = 0x1200524cu32.wrapping_add(cpu.esi); cpu.esi = v; }
  { let v: u32 = 0x12005590u32; cpu.edi = v; }
  { cpu.movs(4, false); }
  { cpu.movs(4, false); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x120057a4u32, v); }
  { cpu.movs(4, false); }
  pc = 0x120021ec; continue;
 }
 0x1200219a => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub8(cpu.r8(0xffffffffu32.wrapping_add(cpu.ecx)), 0x0u8); }
  if !cpu.zf { pc = 0x120020ed; continue; }
  pc = 0x120021a6; continue;
 }
 0x120021a6 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x120021a8; continue;
 }
 0x120021a8 => {
  { let v: u8 = cpu.r8(0x120056a1u32.wrapping_add(cpu.eax)) | 0x8u8; cpu.w8(0x120056a1u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffu32); }
  if cpu.cf { pc = 0x120021a8; continue; }
  pc = 0x120021b7; continue;
 }
 0x120021b7 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x120021bd); f_12002252(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x120057a4u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0x1200559cu32, v); }
  pc = 0x120021d2; continue;
 }
 0x120021cb => {
  { let v: u32 = cpu.r32(0x1200559cu32) & 0x0u32; cpu.w32(0x1200559cu32, v); }
  pc = 0x120021d2; continue;
 }
 0x120021d2 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x12005590u32; cpu.edi = v; }
  { cpu.stos(4, false); }
  { cpu.stos(4, false); }
  { cpu.stos(4, false); }
  pc = 0x120021ec; continue;
 }
 0x120021de => {
  { cpu.sub32(cpu.r32(0x12005528u32), 0x0u32); }
  if cpu.zf { pc = 0x120021f6; continue; }
  pc = 0x120021e7; continue;
 }
 0x120021e7 => {
  cpu.push(0x120021ec); f_12002285(cpu);
  pc = 0x120021ec; continue;
 }
 0x120021ec => {
  cpu.push(0x120021f1); f_120022ae(cpu);
  pc = 0x12002082; continue;
 }
 0x120021f6 => {
  { let v: u32 = cpu.or32(cpu.esi, 0xffffffffu32); cpu.esi = v; }
  pc = 0x120021f9; continue;
 }
 0x120021f9 => {
  { let v = 0x19u32; cpu.push(v); }
  cpu.push(0x12002200); f_12001d77(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12002208(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12002208); }
 let mut pc: u32 = 0x12002208;
 loop { match pc {
 0x12002208 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x12005528u32) & 0x0u32; cpu.w32(0x12005528u32, v); }
  { cpu.sub32(cpu.eax, 0xfffffffeu32); }
  if !cpu.zf { pc = 0x12002228; continue; }
  pc = 0x12002218; continue;
 }
 0x12002218 => {
  { let v: u32 = 0x1u32; cpu.w32(0x12005528u32, v); }
  pc = cpu.r32(0x12004080u32); continue;
 }
 0x12002228 => {
  { cpu.sub32(cpu.eax, 0xfffffffdu32); }
  if !cpu.zf { pc = 0x1200223d; continue; }
  pc = 0x1200222d; continue;
 }
 0x1200222d => {
  { let v: u32 = 0x1u32; cpu.w32(0x12005528u32, v); }
  pc = cpu.r32(0x1200407cu32); continue;
 }
 0x1200223d => {
  { cpu.sub32(cpu.eax, 0xfffffffcu32); }
  if !cpu.zf { pc = 0x12002251; continue; }
  pc = 0x12002242; continue;
 }
 0x12002242 => {
  { let v: u32 = cpu.r32(0x12005558u32); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x12005528u32, v); }
  pc = 0x12002251; continue;
 }
 0x12002251 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12002252(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12002252); }
 let mut pc: u32 = 0x12002252;
 loop { match pc {
 0x12002252 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, 0x3a4u32); cpu.eax = v; }
  if cpu.zf { pc = 0x1200227f; continue; }
  pc = 0x1200225d; continue;
 }
 0x1200225d => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x4u32); cpu.eax = v; }
  if cpu.zf { pc = 0x12002279; continue; }
  pc = 0x12002262; continue;
 }
 0x12002262 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0xdu32); cpu.eax = v; }
  if cpu.zf { pc = 0x12002273; continue; }
  pc = 0x12002267; continue;
 }
 0x12002267 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x1200226d; continue; }
  pc = 0x1200226a; continue;
 }
 0x1200226a => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1200226d => {
  { let v: u32 = 0x404u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12002273 => {
  { let v: u32 = 0x412u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12002279 => {
  { let v: u32 = 0x804u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1200227f => {
  { let v: u32 = 0x411u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12002285(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12002285); }
 let mut pc: u32 = 0x12002285;
 loop { match pc {
 0x12002285 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x40u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x120056a0u32; cpu.edi = v; }
  { cpu.stos(4, true); }
  { cpu.stos(1, false); }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = 0x12005590u32; cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x12005580u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x1200559cu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x120057a4u32, v); }
  { cpu.stos(4, false); }
  { cpu.stos(4, false); }
  { cpu.stos(4, false); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120022ae(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120022ae); }
 let mut pc: u32 = 0x120022ae;
 loop { match pc {
 0x120022ae => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x514u32); cpu.esp = v; }
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x12005580u32); cpu.push(v); }
  let t = cpu.r32(0x12004078u32); cpu.push(0x120022c8); cpu.call(t);
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x120023e7; continue; }
  pc = 0x120022d1; continue;
 }
 0x120022d1 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x100u32; cpu.esi = v; }
  pc = 0x120022d8; continue;
 }
 0x120022d8 => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xfffffeecu32.wrapping_add(cpu.ebp).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.cf { pc = 0x120022d8; continue; }
  pc = 0x120022e4; continue;
 }
 0x120022e4 => {
  { let v: u8 = cpu.r8(0xfffffff2u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = 0x20u8; cpu.w8(0xfffffeecu32.wrapping_add(cpu.ebp), v); }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x12002329; continue; }
  pc = 0x120022f2; continue;
 }
 0x120022f2 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0xfffffff3u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  pc = 0x120022f7; continue;
 }
 0x120022f7 => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.edx)) as u32; cpu.ecx = v; }
  { let v: u32 = (cpu.eax as u8) as u32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1200231e; continue; }
  pc = 0x12002301; continue;
 }
 0x12002301 => {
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
  pc = 0x1200231e; continue;
 }
 0x1200231e => {
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.edx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if !cpu.zf { pc = 0x120022f7; continue; }
  pc = 0x12002327; continue;
 }
 0x12002327 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x12002329; continue;
 }
 0x12002329 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0xfffffaecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.r32(0x120057a4u32); cpu.push(v); }
  { let v = cpu.r32(0x12005580u32); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffeecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x1200234d); f_12003422(cpu);
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0xfffffdecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.r32(0x12005580u32); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffeecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x120057a4u32); cpu.push(v); }
  cpu.push(0x12002371); f_120031d3(cpu);
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0xfffffcecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.r32(0x12005580u32); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffeecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x200u32; cpu.push(v); }
  { let v = cpu.r32(0x120057a4u32); cpu.push(v); }
  cpu.push(0x12002399); f_120031d3(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x5cu32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0xfffffaecu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x120023a4; continue;
 }
 0x120023a4 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { cpu.and8((cpu.edx as u8), 0x1u8); }
  if cpu.zf { pc = 0x120023c2; continue; }
  pc = 0x120023ac; continue;
 }
 0x120023ac => {
  { let v: u8 = cpu.r8(0x120056a1u32.wrapping_add(cpu.eax)) | 0x10u8; cpu.w8(0x120056a1u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0xfffffdecu32.wrapping_add(cpu.ebp).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  pc = 0x120023ba; continue;
 }
 0x120023ba => {
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x120055a0u32.wrapping_add(cpu.eax), v); }
  pc = 0x120023de; continue;
 }
 0x120023c2 => {
  { cpu.and8((cpu.edx as u8), 0x2u8); }
  if cpu.zf { pc = 0x120023d7; continue; }
  pc = 0x120023c7; continue;
 }
 0x120023c7 => {
  { let v: u8 = cpu.r8(0x120056a1u32.wrapping_add(cpu.eax)) | 0x20u8; cpu.w8(0x120056a1u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0xfffffcecu32.wrapping_add(cpu.ebp).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  pc = 0x120023ba; continue;
 }
 0x120023d7 => {
  { let v: u8 = cpu.r8(0x120055a0u32.wrapping_add(cpu.eax)) & 0x0u8; cpu.w8(0x120055a0u32.wrapping_add(cpu.eax), v); }
  pc = 0x120023de; continue;
 }
 0x120023de => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.cf { pc = 0x120023a4; continue; }
  pc = 0x120023e5; continue;
 }
 0x120023e5 => {
  pc = 0x12002430; continue;
 }
 0x120023e7 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x100u32; cpu.esi = v; }
  pc = 0x120023ee; continue;
 }
 0x120023ee => {
  { cpu.sub32(cpu.eax, 0x41u32); }
  if cpu.cf { pc = 0x1200240c; continue; }
  pc = 0x120023f3; continue;
 }
 0x120023f3 => {
  { cpu.sub32(cpu.eax, 0x5au32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1200240c; continue; }
  pc = 0x120023f8; continue;
 }
 0x120023f8 => {
  { let v: u8 = cpu.r8(0x120056a1u32.wrapping_add(cpu.eax)) | 0x10u8; cpu.w8(0x120056a1u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8).wrapping_add(0x20u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  pc = 0x12002404; continue;
 }
 0x12002404 => {
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x120055a0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1200242b; continue;
 }
 0x1200240c => {
  { cpu.sub32(cpu.eax, 0x61u32); }
  if cpu.cf { pc = 0x12002424; continue; }
  pc = 0x12002411; continue;
 }
 0x12002411 => {
  { cpu.sub32(cpu.eax, 0x7au32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x12002424; continue; }
  pc = 0x12002416; continue;
 }
 0x12002416 => {
  { let v: u8 = cpu.r8(0x120056a1u32.wrapping_add(cpu.eax)) | 0x20u8; cpu.w8(0x120056a1u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8).wrapping_sub(0x20u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  pc = 0x12002404; continue;
 }
 0x12002424 => {
  { let v: u8 = cpu.r8(0x120055a0u32.wrapping_add(cpu.eax)) & 0x0u8; cpu.w8(0x120055a0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1200242b; continue;
 }
 0x1200242b => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.cf { pc = 0x120023ee; continue; }
  pc = 0x12002430; continue;
 }
 0x12002430 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12002433(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12002433); }
 let mut pc: u32 = 0x12002433;
 loop { match pc {
 0x12002433 => {
  { cpu.sub32(cpu.r32(0x120058c8u32), 0x0u32); }
  if !cpu.zf { pc = 0x1200244e; continue; }
  pc = 0x1200243c; continue;
 }
 0x1200243c => {
  { let v = 0xfffffffdu32; cpu.push(v); }
  cpu.push(0x12002443); f_1200205b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x120058c8u32, v); }
  pc = 0x1200244e; continue;
 }
 0x1200244e => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12002450(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12002450); }
 let mut pc: u32 = 0x12002450;
 loop { match pc {
 0x12002450 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { cpu.sub32(cpu.edi, cpu.esi); }
  if (cpu.cf || cpu.zf) { pc = 0x12002470; continue; }
  pc = 0x12002468; continue;
 }
 0x12002468 => {
  { cpu.sub32(cpu.edi, cpu.eax); }
  if cpu.cf { pc = 0x120025e8; continue; }
  pc = 0x12002470; continue;
 }
 0x12002470 => {
  { cpu.and32(cpu.edi, 0x3u32); }
  if !cpu.zf { pc = 0x1200248c; continue; }
  pc = 0x12002478; continue;
 }
 0x12002478 => {
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx & 0x3u32; cpu.edx = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x120024ac; continue; }
  pc = 0x12002483; continue;
 }
 0x12002483 => {
  { cpu.movs(4, true); }
  pc = cpu.r32(0x12002598u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x1200248c => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = 0x3u32; cpu.edx = v; }
  { let v: u32 = cpu.sub32(cpu.ecx, 0x4u32); cpu.ecx = v; }
  if cpu.cf { pc = 0x120024a4; continue; }
  pc = 0x12002498; continue;
 }
 0x12002498 => {
  { let v: u32 = cpu.eax & 0x3u32; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.eax); cpu.ecx = v; }
  pc = cpu.r32(0x120024b0u32.wrapping_add(cpu.eax.wrapping_mul(4))); continue;
 }
 0x120024a4 => {
  pc = cpu.r32(0x120025a8u32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x120024ac => {
  pc = cpu.r32(0x1200252cu32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x120024c0 => {
  { let v: u32 = cpu.edx & cpu.ecx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.esi.wrapping_add(0x3u32); cpu.esi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x3u32); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x120024ac; continue; }
  pc = 0x120024e0; continue;
 }
 0x120024e0 => {
  { cpu.movs(4, true); }
  pc = cpu.r32(0x12002598u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x120024ec => {
  { let v: u32 = cpu.edx & cpu.ecx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x2u32); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x120024ac; continue; }
  pc = 0x12002506; continue;
 }
 0x12002506 => {
  { cpu.movs(4, true); }
  pc = cpu.r32(0x12002598u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x12002510 => {
  { let v: u32 = cpu.edx & cpu.ecx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x120024ac; continue; }
  pc = 0x12002520; continue;
 }
 0x12002520 => {
  { cpu.movs(4, true); }
  pc = cpu.r32(0x12002598u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x1200254c => {
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe4u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x12002554; continue;
 }
 0x12002554 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1200255c; continue;
 }
 0x1200255c => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffecu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x12002564; continue;
 }
 0x12002564 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1200256c; continue;
 }
 0x1200256c => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x12002574; continue;
 }
 0x12002574 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1200257c; continue;
 }
 0x1200257c => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.edi, cpu.eax); cpu.edi = v; }
  pc = 0x1200258f; continue;
 }
 0x1200258f => {
  pc = cpu.r32(0x12002598u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x120025a8 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x120025b0 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x120025bc => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x120025d0 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x120025e8 => {
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.esi = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.edi.wrapping_mul(1)); cpu.edi = v; }
  { cpu.and32(cpu.edi, 0x3u32); }
  if !cpu.zf { pc = 0x1200261c; continue; }
  pc = 0x120025f8; continue;
 }
 0x120025f8 => {
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx & 0x3u32; cpu.edx = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x12002610; continue; }
  pc = 0x12002603; continue;
 }
 0x12002603 => {
  { cpu.df = true; }
  { cpu.movs(4, true); }
  { cpu.df = false; }
  pc = cpu.r32(0x12002730u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x12002610 => {
  { let v: u32 = cpu.neg32(cpu.ecx); cpu.ecx = v; }
  pc = cpu.r32(0x120026e0u32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x1200261c => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = 0x3u32; cpu.edx = v; }
  { cpu.sub32(cpu.ecx, 0x4u32); }
  if cpu.cf { pc = 0x12002634; continue; }
  pc = 0x12002628; continue;
 }
 0x12002628 => {
  { let v: u32 = cpu.eax & 0x3u32; cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.ecx, cpu.eax); cpu.ecx = v; }
  pc = cpu.r32(0x12002638u32.wrapping_add(cpu.eax.wrapping_mul(4))); continue;
 }
 0x12002634 => {
  pc = cpu.r32(0x12002730u32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x12002648 => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & cpu.ecx; cpu.edx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x12002610; continue; }
  pc = 0x1200265a; continue;
 }
 0x1200265a => {
  { cpu.df = true; }
  { cpu.movs(4, true); }
  { cpu.df = false; }
  pc = cpu.r32(0x12002730u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x12002668 => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & cpu.ecx; cpu.edx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.esi.wrapping_sub(0x2u32); cpu.esi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(0x2u32); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x12002610; continue; }
  pc = 0x12002684; continue;
 }
 0x12002684 => {
  { cpu.df = true; }
  { cpu.movs(4, true); }
  { cpu.df = false; }
  pc = cpu.r32(0x12002730u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x12002690 => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & cpu.ecx; cpu.edx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.esi.wrapping_sub(0x3u32); cpu.esi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(0x3u32); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x12002610; continue; }
  pc = 0x120026b6; continue;
 }
 0x120026b6 => {
  { cpu.df = true; }
  { cpu.movs(4, true); }
  { cpu.df = false; }
  pc = cpu.r32(0x12002730u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x120026e4 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x120026ec; continue;
 }
 0x120026ec => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x120026f4; continue;
 }
 0x120026f4 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x120026fc; continue;
 }
 0x120026fc => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x12002704; continue;
 }
 0x12002704 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1200270c; continue;
 }
 0x1200270c => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x12002714; continue;
 }
 0x12002714 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.edi, cpu.eax); cpu.edi = v; }
  pc = 0x12002727; continue;
 }
 0x12002727 => {
  pc = cpu.r32(0x12002730u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x12002740 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12002748 => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12002758 => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1200276c => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120024b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120024b0); }
 let mut pc: u32 = 0x120024b0;
 loop { match pc {
 0x120024ac => {
  pc = cpu.r32(0x1200252cu32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x120024b0 => {
  { let v: u32 = cpu.eax & 0xc0901200u32; cpu.eax = v; }
  { let v: u8 = cpu.and8((cpu.eax as u8), 0x0u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.adc8(((cpu.ecx >> 8) as u8), ((cpu.eax >> 8) as u8)); cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u8 = cpu.and8((cpu.eax as u8), 0x0u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.adc8((cpu.edx as u8), cpu.r8(0x0u32.wrapping_add(cpu.eax))); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0xd1231200u32; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.esi.wrapping_add(0x3u32); cpu.esi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x3u32); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x120024ac; continue; }
  pc = 0x120024e0; continue;
 }
 0x120024e0 => {
  { cpu.movs(4, true); }
  pc = cpu.r32(0x12002598u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x1200254c => {
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe4u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x12002554; continue;
 }
 0x12002554 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1200255c; continue;
 }
 0x1200255c => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffecu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x12002564; continue;
 }
 0x12002564 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1200256c; continue;
 }
 0x1200256c => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x12002574; continue;
 }
 0x12002574 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1200257c; continue;
 }
 0x1200257c => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.edi, cpu.eax); cpu.edi = v; }
  pc = 0x1200258f; continue;
 }
 0x1200258f => {
  pc = cpu.r32(0x12002598u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x120025a8 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x120025b0 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x120025bc => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x120025d0 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12002598(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12002598); }
 let mut pc: u32 = 0x12002598;
 loop { match pc {
 0x12002598 => {
  { cpu.and8((cpu.eax as u8), 0x25u8); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)).wrapping_add((cpu.edx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = 0x25u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)).wrapping_add((cpu.edx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0xd0120025u32; cpu.esp = v; }
  { let v: u32 = cpu.eax & 0x458b1200u32; cpu.eax = v; }
  { let v: u8 = cpu.or8(cpu.r8(0x5fu32.wrapping_add(cpu.esi)), (cpu.ebx as u8)); cpu.w8(0x5fu32.wrapping_add(cpu.esi), v); }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12002638(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12002638); }
 let mut pc: u32 = 0x12002638;
 loop { match pc {
 0x12002610 => {
  { let v: u32 = cpu.neg32(cpu.ecx); cpu.ecx = v; }
  pc = cpu.r32(0x120026e0u32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x12002638 => {
  cpu.unimplemented(0x12002638, "Daa");
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)).wrapping_add((cpu.edx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  {  }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)).wrapping_add((cpu.edx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v = 0x90120026u32; cpu.push(v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)).wrapping_add((cpu.edx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & cpu.ecx; cpu.edx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x12002610; continue; }
  pc = 0x1200265a; continue;
 }
 0x1200265a => {
  { cpu.df = true; }
  { cpu.movs(4, true); }
  { cpu.df = false; }
  pc = cpu.r32(0x12002730u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x120026e4 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x120026ec; continue;
 }
 0x120026ec => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x120026f4; continue;
 }
 0x120026f4 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x120026fc; continue;
 }
 0x120026fc => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x12002704; continue;
 }
 0x12002704 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1200270c; continue;
 }
 0x1200270c => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x12002714; continue;
 }
 0x12002714 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.edi, cpu.eax); cpu.edi = v; }
  pc = 0x12002727; continue;
 }
 0x12002727 => {
  pc = cpu.r32(0x12002730u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x12002740 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12002748 => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12002758 => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1200276c => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120026e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120026e0); }
 let mut pc: u32 = 0x120026e0;
 loop { match pc {
 0x120026e0 => {
  cpu.unimplemented(0x120026e0, "Daa");
  cpu.unimplemented(0x120026e1, "Daa");
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)).wrapping_add((cpu.edx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.edi, cpu.eax); cpu.edi = v; }
  pc = cpu.r32(0x12002730u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x12002740 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12002748 => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12002758 => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1200276c => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12002730(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12002730); }
 let mut pc: u32 = 0x12002730;
 loop { match pc {
 0x12002730 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  cpu.unimplemented(0x12002731, "Daa");
  { let v: u8 = cpu.add8(cpu.r8(0x0u32.wrapping_add(cpu.edx)), (cpu.edx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  cpu.unimplemented(0x12002735, "Daa");
  { let v: u8 = cpu.add8(cpu.r8(0x0u32.wrapping_add(cpu.edx)), (cpu.edx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.unimplemented(0x12002739, "Daa");
  { let v: u8 = cpu.add8(cpu.r8(0x0u32.wrapping_add(cpu.edx)), (cpu.edx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  cpu.unimplemented(0x1200273c, "Insb");
  cpu.unimplemented(0x1200273d, "Daa");
  { let v: u8 = cpu.add8(cpu.r8(0x0u32.wrapping_add(cpu.edx)), (cpu.edx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12002785(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12002785); }
 let mut pc: u32 = 0x12002785;
 loop { match pc {
 0x12002785 => {
  { let v = 0x140u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x120057a8u32); cpu.push(v); }
  let t = cpu.r32(0x12004074u32); cpu.push(0x12002798); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.eax; cpu.w32(0x1200557cu32, v); }
  if !cpu.zf { pc = 0x120027a2; continue; }
  pc = 0x120027a1; continue;
 }
 0x120027a1 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x120027a2 => {
  { let v: u32 = cpu.r32(0x12005574u32) & 0x0u32; cpu.w32(0x12005574u32, v); }
  { let v: u32 = cpu.and32(cpu.r32(0x12005578u32), 0x0u32); cpu.w32(0x12005578u32, v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x12005570u32, v); }
  { let v: u32 = 0x10u32; cpu.w32(0x12005568u32, v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120027c3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120027c3); }
 let mut pc: u32 = 0x120027c3;
 loop { match pc {
 0x120027c3 => {
  { let v: u32 = cpu.r32(0x12005578u32); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1200557cu32); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.ecx = v; }
  pc = 0x120027d3; continue;
 }
 0x120027d3 => {
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.cf { pc = 0x120027eb; continue; }
  pc = 0x120027d7; continue;
 }
 0x120027d7 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.r32(0xcu32.wrapping_add(cpu.eax))); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0x100000u32); }
  if cpu.cf { pc = 0x120027ed; continue; }
  pc = 0x120027e6; continue;
 }
 0x120027e6 => {
  { let v: u32 = cpu.eax.wrapping_add(0x14u32); cpu.eax = v; }
  pc = 0x120027d3; continue;
 }
 0x120027eb => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x120027ed; continue;
 }
 0x120027ed => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120027ee(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120027ee); }
 let mut pc: u32 = 0x120027ee;
 loop { match pc {
 0x120027ee => {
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
  if !cpu.zf { pc = 0x120028b4; continue; }
  pc = 0x12002835; continue;
 }
 0x12002835 => {
  { let v: u32 = cpu.sar32(cpu.ecx, 4u32); cpu.ecx = v; }
  { let v = 0x3fu32; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.ecx, cpu.edi); }
  if (cpu.cf || cpu.zf) { pc = 0x12002846; continue; }
  pc = 0x12002843; continue;
 }
 0x12002843 => {
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x12002846; continue;
 }
 0x12002846 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(1))); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x8u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(1)))); }
  if !cpu.zf { pc = 0x12002898; continue; }
  pc = 0x12002850; continue;
 }
 0x12002850 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x20u32); }
  if !cpu.cf { pc = 0x12002874; continue; }
  pc = 0x12002858; continue;
 }
 0x12002858 => {
  { let v: u32 = 0x80000000u32; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.edi, (cpu.ecx & 0xff)); cpu.edi = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = !cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))) & cpu.edi; cpu.w32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4)), v); }
  { let v: u8 = cpu.dec8(cpu.r8(0x0u32.wrapping_add(cpu.ecx))); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  if !cpu.zf { pc = 0x12002898; continue; }
  pc = 0x1200286d; continue;
 }
 0x1200286d => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) & cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x12002898; continue;
 }
 0x12002874 => {
  { let v: u32 = cpu.ecx.wrapping_add(0xffffffe0u32); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.edi, (cpu.ecx & 0xff)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = !cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.r32(0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))) & cpu.edi; cpu.w32(0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4)), v); }
  { let v: u8 = cpu.dec8(cpu.r8(0x0u32.wrapping_add(cpu.ecx))); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  if !cpu.zf { pc = 0x12002898; continue; }
  pc = 0x12002892; continue;
 }
 0x12002892 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)) & cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  pc = 0x12002898; continue;
 }
 0x12002898 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(1))); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(1))); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(1))); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(1))); cpu.edi = v; }
  { let v: u32 = cpu.ebx.wrapping_add(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.ebx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x120028b4; continue;
 }
 0x120028b4 => {
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v: u32 = cpu.sar32(cpu.edi, 4u32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.edi, 0x3fu32); }
  if (cpu.cf || cpu.zf) { pc = 0x120028c2; continue; }
  pc = 0x120028bf; continue;
 }
 0x120028bf => {
  { let v = 0x3fu32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x120028c2; continue;
 }
 0x120028c2 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x1u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x12002971; continue; }
  pc = 0x120028d1; continue;
 }
 0x120028d1 => {
  { let v: u32 = cpu.edx.wrapping_sub(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 4u32); cpu.ecx = v; }
  { let v = 0x3fu32; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  { cpu.sub32(cpu.ecx, cpu.edx); }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  if (cpu.cf || cpu.zf) { pc = 0x120028ed; continue; }
  pc = 0x120028e8; continue;
 }
 0x120028e8 => {
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  pc = 0x120028ed; continue;
 }
 0x120028ed => {
  { let v: u32 = cpu.ebx.wrapping_add(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.sar32(cpu.edi, 4u32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.edx); }
  if (cpu.cf || cpu.zf) { pc = 0x120028ff; continue; }
  pc = 0x120028fd; continue;
 }
 0x120028fd => {
  { let v: u32 = cpu.edx; cpu.edi = v; }
  pc = 0x120028ff; continue;
 }
 0x120028ff => {
  { cpu.sub32(cpu.ecx, cpu.edi); }
  if cpu.zf { pc = 0x1200296e; continue; }
  pc = 0x12002903; continue;
 }
 0x12002903 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.r32(0x8u32.wrapping_add(cpu.ecx))); }
  if !cpu.zf { pc = 0x12002956; continue; }
  pc = 0x1200290e; continue;
 }
 0x1200290e => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x20u32); }
  if !cpu.cf { pc = 0x12002932; continue; }
  pc = 0x12002916; continue;
 }
 0x12002916 => {
  { let v: u32 = 0x80000000u32; cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.edx, (cpu.ecx & 0xff)); cpu.edx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = !cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))) & cpu.edx; cpu.w32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4)), v); }
  { let v: u8 = cpu.dec8(cpu.r8(0x0u32.wrapping_add(cpu.ecx))); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  if !cpu.zf { pc = 0x12002956; continue; }
  pc = 0x1200292b; continue;
 }
 0x1200292b => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) & cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x12002956; continue;
 }
 0x12002932 => {
  { let v: u32 = cpu.ecx.wrapping_add(0xffffffe0u32); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.edx, (cpu.ecx & 0xff)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = !cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.r32(0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))) & cpu.edx; cpu.w32(0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4)), v); }
  { let v: u8 = cpu.dec8(cpu.r8(0x0u32.wrapping_add(cpu.ecx))); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  if !cpu.zf { pc = 0x12002956; continue; }
  pc = 0x12002950; continue;
 }
 0x12002950 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)) & cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  pc = 0x12002956; continue;
 }
 0x12002956 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  pc = 0x1200296e; continue;
 }
 0x1200296e => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  pc = 0x12002971; continue;
 }
 0x12002971 => {
  { cpu.sub32(cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x12002980; continue; }
  pc = 0x12002977; continue;
 }
 0x12002977 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), cpu.edi); }
  if cpu.zf { pc = 0x12002a09; continue; }
  pc = 0x12002980; continue;
 }
 0x12002980 => {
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
  if !cpu.zf { pc = 0x12002a09; continue; }
  pc = 0x120029a6; continue;
 }
 0x120029a6 => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub32(cpu.edi, 0x20u32); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xfu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.inc8((cpu.ecx as u8)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x4u32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  if !cpu.cf { pc = 0x120029dd; continue; }
  pc = 0x120029b8; continue;
 }
 0x120029b8 => {
  { cpu.sub8(cpu.r8(0xfu32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x120029cc; continue; }
  pc = 0x120029be; continue;
 }
 0x120029be => {
  { let v: u32 = 0x80000000u32; cpu.ebx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.ebx, (cpu.ecx & 0xff)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x120029cc; continue;
 }
 0x120029cc => {
  { let v: u32 = 0x80000000u32; cpu.ebx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.ebx, (cpu.ecx & 0xff)); cpu.ebx = v; }
  { let v: u32 = 0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), cpu.ebx); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x12002a06; continue;
 }
 0x120029dd => {
  { cpu.sub8(cpu.r8(0xfu32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x120029f3; continue; }
  pc = 0x120029e3; continue;
 }
 0x120029e3 => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.ebx = v; }
  { let v: u32 = cpu.shr32(cpu.ebx, (cpu.ecx & 0xff)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)) | cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  pc = 0x120029f3; continue;
 }
 0x120029f3 => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.edi, (cpu.ecx & 0xff)); cpu.edi = v; }
  { let v: u32 = 0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), cpu.edi); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x12002a06; continue;
 }
 0x12002a06 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  pc = 0x12002a09; continue;
 }
 0x12002a09 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(1)), v); }
  { let v: u32 = cpu.dec32(cpu.r32(0x0u32.wrapping_add(cpu.eax))); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if !cpu.zf { pc = 0x12002b14; continue; }
  pc = 0x12002a1a; continue;
 }
 0x12002a1a => {
  { let v: u32 = cpu.r32(0x12005574u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12002b06; continue; }
  pc = 0x12002a27; continue;
 }
 0x12002a27 => {
  { let v: u32 = cpu.r32(0x1200556cu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1200405cu32); cpu.edi = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 15u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.r32(0xcu32.wrapping_add(cpu.eax))); cpu.ecx = v; }
  { let v: u32 = 0x8000u32; cpu.ebx = v; }
  { let v = 0x4000u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x12002a47); cpu.call(t);
  { let v: u32 = cpu.r32(0x1200556cu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x12005574u32); cpu.eax = v; }
  { let v: u32 = 0x80000000u32; cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.edx, (cpu.ecx & 0xff)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)) | cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x12005574u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1200556cu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4))) & 0x0u32; cpu.w32(0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0x12005574u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u8 = cpu.dec8(cpu.r8(0x43u32.wrapping_add(cpu.eax))); cpu.w8(0x43u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x12005574u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.sub8(cpu.r8(0x43u32.wrapping_add(cpu.ecx)), 0x0u8); }
  if !cpu.zf { pc = 0x12002a94; continue; }
  pc = 0x12002a8b; continue;
 }
 0x12002a8b => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)) & 0xfffffffeu32; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x12005574u32); cpu.eax = v; }
  pc = 0x12002a94; continue;
 }
 0x12002a94 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.eax)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x12002b06; continue; }
  pc = 0x12002a9a; continue;
 }
 0x12002a9a => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.push(v); }
  let t = cpu.edi; cpu.push(0x12002aa2); cpu.call(t);
  { let v: u32 = cpu.r32(0x12005574u32); cpu.eax = v; }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x120057a8u32); cpu.push(v); }
  let t = cpu.r32(0x12004060u32); cpu.push(0x12002ab8); cpu.call(t);
  { let v: u32 = cpu.r32(0x12005578u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1200557cu32); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x12005574u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.eax); cpu.ecx = v; }
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(1)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12002ae1); f_12003570(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0x12005578u32)); cpu.w32(0x12005578u32, v); }
  { cpu.sub32(cpu.eax, cpu.r32(0x12005574u32)); }
  if (cpu.cf || cpu.zf) { pc = 0x12002af8; continue; }
  pc = 0x12002af5; continue;
 }
 0x12002af5 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x14u32); cpu.eax = v; }
  pc = 0x12002af8; continue;
 }
 0x12002af8 => {
  { let v: u32 = cpu.r32(0x1200557cu32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x12005570u32, v); }
  pc = 0x12002b09; continue;
 }
 0x12002b06 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x12002b09; continue;
 }
 0x12002b09 => {
  { let v: u32 = cpu.eax; cpu.w32(0x12005574u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0x1200556cu32, v); }
  pc = 0x12002b14; continue;
 }
 0x12002b14 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12002b19(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12002b19); }
 let mut pc: u32 = 0x12002b19;
 loop { match pc {
 0x12002b19 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x12005578u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1200557cu32); cpu.edx = v; }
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
  if (cpu.sf == cpu.of) { pc = 0x12002b59; continue; }
  pc = 0x12002b4b; continue;
 }
 0x12002b4b => {
  { let v: u32 = cpu.esi | 0xffffffffu32; cpu.esi = v; }
  { let v: u32 = cpu.shr32(cpu.esi, (cpu.ecx & 0xff)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x12002b69; continue;
 }
 0x12002b59 => {
  { let v: u32 = cpu.ecx.wrapping_add(0xffffffe0u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax | 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.shr32(cpu.eax, (cpu.ecx & 0xff)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x12002b69; continue;
 }
 0x12002b69 => {
  { let v: u32 = cpu.r32(0x12005570u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.edi); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  if !cpu.cf { pc = 0x12002b90; continue; }
  pc = 0x12002b77; continue;
 }
 0x12002b77 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.ecx & cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.edi & cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.or32(cpu.ecx, cpu.edi); cpu.ecx = v; }
  if !cpu.zf { pc = 0x12002b90; continue; }
  pc = 0x12002b85; continue;
 }
 0x12002b85 => {
  { let v: u32 = cpu.ebx.wrapping_add(0x14u32); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  if cpu.cf { pc = 0x12002b77; continue; }
  pc = 0x12002b90; continue;
 }
 0x12002b90 => {
  { cpu.sub32(cpu.ebx, cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); }
  if !cpu.zf { pc = 0x12002c0e; continue; }
  pc = 0x12002b95; continue;
 }
 0x12002b95 => {
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  pc = 0x12002b97; continue;
 }
 0x12002b97 => {
  { cpu.sub32(cpu.ebx, cpu.eax); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  if !cpu.cf { pc = 0x12002bb3; continue; }
  pc = 0x12002b9e; continue;
 }
 0x12002b9e => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.ecx & cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.edi & cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.or32(cpu.ecx, cpu.edi); cpu.ecx = v; }
  if !cpu.zf { pc = 0x12002bb1; continue; }
  pc = 0x12002bac; continue;
 }
 0x12002bac => {
  { let v: u32 = cpu.ebx.wrapping_add(0x14u32); cpu.ebx = v; }
  pc = 0x12002b97; continue;
 }
 0x12002bb1 => {
  { cpu.sub32(cpu.ebx, cpu.eax); }
  pc = 0x12002bb3; continue;
 }
 0x12002bb3 => {
  if !cpu.zf { pc = 0x12002c0e; continue; }
  pc = 0x12002bb5; continue;
 }
 0x12002bb5 => {
  { cpu.sub32(cpu.ebx, cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); }
  if !cpu.cf { pc = 0x12002bcb; continue; }
  pc = 0x12002bba; continue;
 }
 0x12002bba => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebx)), 0x0u32); }
  if !cpu.zf { pc = 0x12002bc8; continue; }
  pc = 0x12002bc0; continue;
 }
 0x12002bc0 => {
  { let v: u32 = cpu.ebx.wrapping_add(0x14u32); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x12002bb5; continue;
 }
 0x12002bc8 => {
  { cpu.sub32(cpu.ebx, cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); }
  pc = 0x12002bcb; continue;
 }
 0x12002bcb => {
  if !cpu.zf { pc = 0x12002bf3; continue; }
  pc = 0x12002bcd; continue;
 }
 0x12002bcd => {
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  pc = 0x12002bcf; continue;
 }
 0x12002bcf => {
  { cpu.sub32(cpu.ebx, cpu.eax); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  if !cpu.cf { pc = 0x12002be3; continue; }
  pc = 0x12002bd6; continue;
 }
 0x12002bd6 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebx)), 0x0u32); }
  if !cpu.zf { pc = 0x12002be1; continue; }
  pc = 0x12002bdc; continue;
 }
 0x12002bdc => {
  { let v: u32 = cpu.ebx.wrapping_add(0x14u32); cpu.ebx = v; }
  pc = 0x12002bcf; continue;
 }
 0x12002be1 => {
  { cpu.sub32(cpu.ebx, cpu.eax); }
  pc = 0x12002be3; continue;
 }
 0x12002be3 => {
  if !cpu.zf { pc = 0x12002bf3; continue; }
  pc = 0x12002be5; continue;
 }
 0x12002be5 => {
  cpu.push(0x12002bea); f_12002e22(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x12002c07; continue; }
  pc = 0x12002bf3; continue;
 }
 0x12002bf3 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x12002bf9); f_12002ed3(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x12002c0e; continue; }
  pc = 0x12002c07; continue;
 }
 0x12002c07 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x12002e1d; continue;
 }
 0x12002c0e => {
  { let v: u32 = cpu.ebx; cpu.w32(0x12005570u32, v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0xffffffffu32); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x12002c35; continue; }
  pc = 0x12002c21; continue;
 }
 0x12002c21 => {
  { let v: u32 = cpu.r32(0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4))); cpu.edi = v; }
  { let v: u32 = cpu.ecx & cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.edi & cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.or32(cpu.ecx, cpu.edi); cpu.ecx = v; }
  if !cpu.zf { pc = 0x12002c6c; continue; }
  pc = 0x12002c35; continue;
 }
 0x12002c35 => {
  { let v: u32 = cpu.r32(0xc4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.edx & cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.esi & cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x44u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.or32(cpu.edx, cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  if !cpu.zf { pc = 0x12002c69; continue; }
  pc = 0x12002c52; continue;
 }
 0x12002c52 => {
  { let v: u32 = cpu.r32(0x84u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx & cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.edi & cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edi = v; }
  { let v: u32 = cpu.or32(cpu.edx, cpu.edi); cpu.edx = v; }
  if cpu.zf { pc = 0x12002c52; continue; }
  pc = 0x12002c69; continue;
 }
 0x12002c69 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  pc = 0x12002c6c; continue;
 }
 0x12002c6c => {
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.imul2_32(cpu.ecx, 0x204u32); cpu.ecx = v; }
  { let v: u32 = 0x144u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, cpu.esi); cpu.ecx = v; }
  if !cpu.zf { pc = 0x12002c95; continue; }
  pc = 0x12002c88; continue;
 }
 0x12002c88 => {
  { let v: u32 = cpu.r32(0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4))); cpu.ecx = v; }
  { let v = 0x20u32; cpu.push(v); }
  { let v: u32 = cpu.ecx & cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x12002c95; continue;
 }
 0x12002c95 => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x12002c9e; continue; }
  pc = 0x12002c99; continue;
 }
 0x12002c99 => {
  { let v: u32 = cpu.shl32(cpu.ecx, 1u32); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x12002c95; continue;
 }
 0x12002c9e => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edi.wrapping_mul(8))); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp))); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.sar32(cpu.esi, 4u32); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x3fu32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x12002cbb; continue; }
  pc = 0x12002cb8; continue;
 }
 0x12002cb8 => {
  { let v = 0x3fu32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x12002cbb; continue;
 }
 0x12002cbb => {
  { cpu.sub32(cpu.esi, cpu.edi); }
  if cpu.zf { pc = 0x12002dd0; continue; }
  pc = 0x12002cc3; continue;
 }
 0x12002cc3 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x8u32.wrapping_add(cpu.edx))); }
  if !cpu.zf { pc = 0x12002d2c; continue; }
  pc = 0x12002ccb; continue;
 }
 0x12002ccb => {
  { cpu.sub32(cpu.edi, 0x20u32); }
  if (cpu.sf == cpu.of) { pc = 0x12002cfb; continue; }
  pc = 0x12002cd0; continue;
 }
 0x12002cd0 => {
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
  if !cpu.zf { pc = 0x12002d29; continue; }
  pc = 0x12002cf1; continue;
 }
 0x12002cf1 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)) & cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x12002d2c; continue;
 }
 0x12002cfb => {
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
  if !cpu.zf { pc = 0x12002d29; continue; }
  pc = 0x12002d1e; continue;
 }
 0x12002d1e => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)) & cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  pc = 0x12002d2c; continue;
 }
 0x12002d29 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  pc = 0x12002d2c; continue;
 }
 0x12002d2c => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { cpu.sub32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  if cpu.zf { pc = 0x12002ddc; continue; }
  pc = 0x12002d48; continue;
 }
 0x12002d48 => {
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
  if !cpu.zf { pc = 0x12002dcd; continue; }
  pc = 0x12002d69; continue;
 }
 0x12002d69 => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub32(cpu.esi, 0x20u32); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xbu32.wrapping_add(cpu.ebp), v); }
  if (cpu.sf == cpu.of) { pc = 0x12002d9e; continue; }
  pc = 0x12002d75; continue;
 }
 0x12002d75 => {
  { let v: u8 = cpu.inc8((cpu.ecx as u8)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8(cpu.r8(0xbu32.wrapping_add(cpu.ebp)), 0x0u8); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x4u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  if !cpu.zf { pc = 0x12002d8c; continue; }
  pc = 0x12002d81; continue;
 }
 0x12002d81 => {
  { let v: u32 = 0x80000000u32; cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.edi, (cpu.ecx & 0xff)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)) | cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x12002d8c; continue;
 }
 0x12002d8c => {
  { let v: u32 = 0x80000000u32; cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.edi, (cpu.ecx & 0xff)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4))) | cpu.edi; cpu.w32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x12002dcd; continue;
 }
 0x12002d9e => {
  { let v: u8 = cpu.inc8((cpu.ecx as u8)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8(cpu.r8(0xbu32.wrapping_add(cpu.ebp)), 0x0u8); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x4u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  if !cpu.zf { pc = 0x12002db7; continue; }
  pc = 0x12002daa; continue;
 }
 0x12002daa => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.edi, (cpu.ecx & 0xff)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)) | cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  pc = 0x12002db7; continue;
 }
 0x12002db7 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.esi = v; }
  { let v: u32 = cpu.shr32(cpu.esi, (cpu.ecx & 0xff)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)) | cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x12002dcd; continue;
 }
 0x12002dcd => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  pc = 0x12002dd0; continue;
 }
 0x12002dd0 => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x12002ddf; continue; }
  pc = 0x12002dd4; continue;
 }
 0x12002dd4 => {
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(1)), v); }
  pc = 0x12002ddf; continue;
 }
 0x12002ddc => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  pc = 0x12002ddf; continue;
 }
 0x12002ddf => {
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
  if !cpu.zf { pc = 0x12002e15; continue; }
  pc = 0x12002dfb; continue;
 }
 0x12002dfb => {
  { cpu.sub32(cpu.ebx, cpu.r32(0x12005574u32)); }
  if !cpu.zf { pc = 0x12002e15; continue; }
  pc = 0x12002e03; continue;
 }
 0x12002e03 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x1200556cu32)); }
  if !cpu.zf { pc = 0x12002e15; continue; }
  pc = 0x12002e0e; continue;
 }
 0x12002e0e => {
  { let v: u32 = cpu.and32(cpu.r32(0x12005574u32), 0x0u32); cpu.w32(0x12005574u32, v); }
  pc = 0x12002e15; continue;
 }
 0x12002e15 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.edx); cpu.eax = v; }
  pc = 0x12002e1d; continue;
 }
 0x12002e1d => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12002e22(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12002e22); }
 let mut pc: u32 = 0x12002e22;
 loop { match pc {
 0x12002e22 => {
  { let v: u32 = cpu.r32(0x12005578u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x12005568u32); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.zf { pc = 0x12002e65; continue; }
  pc = 0x12002e35; continue;
 }
 0x12002e35 => {
  { let v: u32 = 0x50u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x1200557cu32); cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x120057a8u32); cpu.push(v); }
  let t = cpu.r32(0x12004088u32); cpu.push(0x12002e50); cpu.call(t);
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x12002eb5; continue; }
  pc = 0x12002e54; continue;
 }
 0x12002e54 => {
  { let v: u32 = cpu.r32(0x12005568u32).wrapping_add(0x10u32); cpu.w32(0x12005568u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x1200557cu32, v); }
  { let v: u32 = cpu.r32(0x12005578u32); cpu.eax = v; }
  pc = 0x12002e65; continue;
 }
 0x12002e65 => {
  { let v: u32 = cpu.r32(0x1200557cu32); cpu.ecx = v; }
  { let v = 0x41c4u32; cpu.push(v); }
  { let v = 0x8u32; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v = cpu.r32(0x120057a8u32); cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.esi = v; }
  let t = cpu.r32(0x12004074u32); cpu.push(0x12002e84); cpu.call(t);
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  if cpu.zf { pc = 0x12002eb5; continue; }
  pc = 0x12002e8b; continue;
 }
 0x12002e8b => {
  { let v = 0x4u32; cpu.push(v); }
  { let v = 0x2000u32; cpu.push(v); }
  { let v = 0x100000u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0x12004084u32); cpu.push(0x12002e9e); cpu.call(t);
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  if !cpu.zf { pc = 0x12002eb9; continue; }
  pc = 0x12002ea5; continue;
 }
 0x12002ea5 => {
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x120057a8u32); cpu.push(v); }
  let t = cpu.r32(0x12004060u32); cpu.push(0x12002eb5); cpu.call(t);
  pc = 0x12002eb5; continue;
 }
 0x12002eb5 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x12002ed0; continue;
 }
 0x12002eb9 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)) | 0xffffffffu32; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0x12005578u32)); cpu.w32(0x12005578u32, v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0xffffffffu32); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x12002ed0; continue;
 }
 0x12002ed0 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12002ed3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12002ed3); }
 let mut pc: u32 = 0x12002ed3;
 loop { match pc {
 0x12002ed3 => {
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
  pc = 0x12002ee5; continue;
 }
 0x12002ee5 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x12002eee; continue; }
  pc = 0x12002ee9; continue;
 }
 0x12002ee9 => {
  { let v: u32 = cpu.shl32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  pc = 0x12002ee5; continue;
 }
 0x12002eee => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v = 0x3fu32; cpu.push(v); }
  { let v: u32 = cpu.imul2_32(cpu.eax, 0x204u32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  { let v: u32 = 0x144u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x12002f03; continue;
 }
 0x12002f03 => {
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax.wrapping_add(0x8u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  if !cpu.zf { pc = 0x12002f03; continue; }
  pc = 0x12002f0f; continue;
 }
 0x12002f0f => {
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v = 0x4u32; cpu.push(v); }
  { let v: u32 = cpu.shl32(cpu.edi, 15u32); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.r32(0xcu32.wrapping_add(cpu.ecx))); cpu.edi = v; }
  { let v = 0x1000u32; cpu.push(v); }
  { let v = 0x8000u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0x12004084u32); cpu.push(0x12002f2a); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x12002f36; continue; }
  pc = 0x12002f2e; continue;
 }
 0x12002f2e => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x12002fc9; continue;
 }
 0x12002f36 => {
  { let v: u32 = 0x7000u32.wrapping_add(cpu.edi); cpu.edx = v; }
  { cpu.sub32(cpu.edi, cpu.edx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x12002f7c; continue; }
  pc = 0x12002f40; continue;
 }
 0x12002f40 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.edi); cpu.eax = v; }
  pc = 0x12002f43; continue;
 }
 0x12002f43 => {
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
  if (cpu.cf || cpu.zf) { pc = 0x12002f43; continue; }
  pc = 0x12002f7c; continue;
 }
 0x12002f7c => {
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
  if !cpu.zf { pc = 0x12002fb9; continue; }
  pc = 0x12002fb6; continue;
 }
 0x12002fb6 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)) | cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  pc = 0x12002fb9; continue;
 }
 0x12002fb9 => {
  { let v: u32 = 0x80000000u32; cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.edx, (cpu.ecx & 0xff)); cpu.edx = v; }
  { let v: u32 = !cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.and32(cpu.r32(0x8u32.wrapping_add(cpu.eax)), cpu.edx); cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  pc = 0x12002fc9; continue;
 }
 0x12002fc9 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12002fce(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12002fce); }
 let mut pc: u32 = 0x12002fce;
 loop { match pc {
 0x12002fce => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0x1200552cu32), cpu.ebx); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.zf { pc = 0x1200301d; continue; }
  pc = 0x12002fdb; continue;
 }
 0x12002fdb => {
  { let v = 0x120043d0u32; cpu.push(v); }
  let t = cpu.r32(0x12004090u32); cpu.push(0x12002fe6); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x12003053; continue; }
  pc = 0x12002fec; continue;
 }
 0x12002fec => {
  { let v: u32 = cpu.r32(0x1200408cu32); cpu.esi = v; }
  { let v = 0x120043c4u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x12002ffa); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.eax; cpu.w32(0x1200552cu32, v); }
  if cpu.zf { pc = 0x12003053; continue; }
  pc = 0x12003003; continue;
 }
 0x12003003 => {
  { let v = 0x120043b4u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x1200300b); cpu.call(t);
  { let v = 0x120043a0u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x12005530u32, v); }
  let t = cpu.esi; cpu.push(0x12003018); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x12005534u32, v); }
  pc = 0x1200301d; continue;
 }
 0x1200301d => {
  { let v: u32 = cpu.r32(0x12005530u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1200303c; continue; }
  pc = 0x12003026; continue;
 }
 0x12003026 => {
  let t = cpu.eax; cpu.push(0x12003028); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x1200303c; continue; }
  pc = 0x1200302e; continue;
 }
 0x1200302e => {
  { let v: u32 = cpu.r32(0x12005534u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1200303c; continue; }
  pc = 0x12003037; continue;
 }
 0x12003037 => {
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.eax; cpu.push(0x1200303a); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x1200303c; continue;
 }
 0x1200303c => {
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x1200552cu32); cpu.push(0x1200304f); cpu.call(t);
  pc = 0x1200304f; continue;
 }
 0x1200304f => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12003053 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1200304f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12003060(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12003060); }
 let mut pc: u32 = 0x12003060;
 loop { match pc {
 0x12003060 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x120030e3; continue; }
  pc = 0x12003069; continue;
 }
 0x12003069 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.and32(cpu.esi, 0x3u32); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  if !cpu.zf { pc = 0x12003084; continue; }
  pc = 0x1200307d; continue;
 }
 0x1200307d => {
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  if !cpu.zf { pc = 0x120030f1; continue; }
  pc = 0x12003082; continue;
 }
 0x12003082 => {
  pc = 0x120030a5; continue;
 }
 0x12003084 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if cpu.zf { pc = 0x120030b2; continue; }
  pc = 0x1200308d; continue;
 }
 0x1200308d => {
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x120030ba; continue; }
  pc = 0x12003091; continue;
 }
 0x12003091 => {
  { cpu.and32(cpu.esi, 0x3u32); }
  if !cpu.zf { pc = 0x12003084; continue; }
  pc = 0x12003099; continue;
 }
 0x12003099 => {
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  if !cpu.zf { pc = 0x120030f1; continue; }
  pc = 0x120030a0; continue;
 }
 0x120030a0 => {
  { let v: u32 = cpu.and32(cpu.ebx, 0x3u32); cpu.ebx = v; }
  if cpu.zf { pc = 0x120030b2; continue; }
  pc = 0x120030a5; continue;
 }
 0x120030a5 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x120030de; continue; }
  pc = 0x120030af; continue;
 }
 0x120030af => {
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  if !cpu.zf { pc = 0x120030a5; continue; }
  pc = 0x120030b2; continue;
 }
 0x120030b2 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x120030ba => {
  { cpu.and32(cpu.edi, 0x3u32); }
  if cpu.zf { pc = 0x120030d4; continue; }
  pc = 0x120030c2; continue;
 }
 0x120030c2 => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if cpu.zf { pc = 0x12003156; continue; }
  pc = 0x120030cc; continue;
 }
 0x120030cc => {
  { cpu.and32(cpu.edi, 0x3u32); }
  if !cpu.zf { pc = 0x120030c2; continue; }
  pc = 0x120030d4; continue;
 }
 0x120030d4 => {
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  if !cpu.zf { pc = 0x12003147; continue; }
  pc = 0x120030db; continue;
 }
 0x120030db => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x120030de; continue;
 }
 0x120030de => {
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  if !cpu.zf { pc = 0x120030db; continue; }
  pc = 0x120030e1; continue;
 }
 0x120030e1 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x120030e3; continue;
 }
 0x120030e3 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x120030e9 => {
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if cpu.zf { pc = 0x120030a0; continue; }
  pc = 0x120030f1; continue;
 }
 0x120030f1 => {
  { let v: u32 = 0x7efefeffu32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax ^ cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { cpu.and32(cpu.eax, 0x81010100u32); }
  if cpu.zf { pc = 0x120030e9; continue; }
  pc = 0x1200310b; continue;
 }
 0x1200310b => {
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x1200313b; continue; }
  pc = 0x1200310f; continue;
 }
 0x1200310f => {
  { cpu.and8(((cpu.edx >> 8) as u8), ((cpu.edx >> 8) as u8)); }
  if cpu.zf { pc = 0x12003131; continue; }
  pc = 0x12003113; continue;
 }
 0x12003113 => {
  { cpu.and32(cpu.edx, 0xff0000u32); }
  if cpu.zf { pc = 0x12003127; continue; }
  pc = 0x1200311b; continue;
 }
 0x1200311b => {
  { cpu.and32(cpu.edx, 0xff000000u32); }
  if !cpu.zf { pc = 0x120030e9; continue; }
  pc = 0x12003123; continue;
 }
 0x12003123 => {
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x1200313f; continue;
 }
 0x12003127 => {
  { let v: u32 = cpu.edx & 0xffffu32; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x1200313f; continue;
 }
 0x12003131 => {
  { let v: u32 = cpu.edx & 0xffu32; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x1200313f; continue;
 }
 0x1200313b => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x1200313f; continue;
 }
 0x1200313f => {
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if cpu.zf { pc = 0x12003151; continue; }
  pc = 0x12003147; continue;
 }
 0x12003147 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x12003149; continue;
 }
 0x12003149 => {
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { pc = 0x12003149; continue; }
  pc = 0x12003151; continue;
 }
 0x12003151 => {
  { let v: u32 = cpu.and32(cpu.ebx, 0x3u32); cpu.ebx = v; }
  if !cpu.zf { pc = 0x120030db; continue; }
  pc = 0x12003156; continue;
 }
 0x12003156 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12003160(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12003160); }
 let mut pc: u32 = 0x12003160;
 loop { match pc {
 0x12003160 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x120031b3; continue; }
  pc = 0x1200316c; continue;
 }
 0x1200316c => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x8u32.wrapping_add(cpu.esp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { cpu.sub32(cpu.edx, 0x4u32); }
  if cpu.cf { pc = 0x120031a7; continue; }
  pc = 0x1200317a; continue;
 }
 0x1200317a => {
  { let v: u32 = cpu.neg32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  if cpu.zf { pc = 0x12003189; continue; }
  pc = 0x12003181; continue;
 }
 0x12003181 => {
  { let v: u32 = cpu.edx.wrapping_sub(cpu.ecx); cpu.edx = v; }
  pc = 0x12003183; continue;
 }
 0x12003183 => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { pc = 0x12003183; continue; }
  pc = 0x12003189; continue;
 }
 0x12003189 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 8u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.edx & 0x3u32; cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  if cpu.zf { pc = 0x120031a7; continue; }
  pc = 0x120031a1; continue;
 }
 0x120031a1 => {
  { cpu.stos(4, true); }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x120031ad; continue; }
  pc = 0x120031a7; continue;
 }
 0x120031a7 => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  if !cpu.zf { pc = 0x120031a7; continue; }
  pc = 0x120031ad; continue;
 }
 0x120031ad => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x120031b3 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120031b8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120031b8); }
 let mut pc: u32 = 0x120031b8;
 loop { match pc {
 0x120031b8 => {
  { let v: u32 = cpu.r32(0x12005538u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x120031d0; continue; }
  pc = 0x120031c1; continue;
 }
 0x120031c1 => {
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.push(v); }
  let t = cpu.eax; cpu.push(0x120031c7); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x120031d0; continue; }
  pc = 0x120031cc; continue;
 }
 0x120031cc => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x120031d0 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120031d3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120031d3); }
 let mut pc: u32 = 0x120031d3;
 loop { match pc {
 0x120031d3 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x120043e8u32; cpu.push(v); }
  { let v = 0x120039a0u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x1cu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.r32(0x12005560u32), cpu.edi); }
  if !cpu.zf { pc = 0x12003249; continue; }
  pc = 0x12003203; continue;
 }
 0x12003203 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x120043e0u32; cpu.push(v); }
  { let v: u32 = 0x100u32; cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0x1200409cu32); cpu.push(0x1200321b); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12003227; continue; }
  pc = 0x1200321f; continue;
 }
 0x1200321f => {
  { let v: u32 = cpu.ebx; cpu.w32(0x12005560u32, v); }
  pc = 0x12003249; continue;
 }
 0x12003227 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x120043dcu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0x12004098u32); cpu.push(0x12003237); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12003361; continue; }
  pc = 0x1200323f; continue;
 }
 0x1200323f => {
  { let v: u32 = 0x2u32; cpu.w32(0x12005560u32, v); }
  pc = 0x12003249; continue;
 }
 0x12003249 => {
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.ebp)), cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1200325e; continue; }
  pc = 0x1200324e; continue;
 }
 0x1200324e => {
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x12003259); f_120033f7(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1200325e; continue;
 }
 0x1200325e => {
  { let v: u32 = cpu.r32(0x12005560u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x12003285; continue; }
  pc = 0x12003268; continue;
 }
 0x12003268 => {
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x12004098u32); cpu.push(0x12003280); cpu.call(t);
  pc = 0x12003363; continue;
 }
 0x12003285 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x12003361; continue; }
  pc = 0x1200328e; continue;
 }
 0x1200328e => {
  { cpu.sub32(cpu.r32(0x20u32.wrapping_add(cpu.ebp)), cpu.edi); }
  if !cpu.zf { pc = 0x1200329b; continue; }
  pc = 0x12003293; continue;
 }
 0x12003293 => {
  { let v: u32 = cpu.r32(0x12005558u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1200329b; continue;
 }
 0x1200329b => {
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
  let t = cpu.r32(0x12004094u32); cpu.push(0x120032b8); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if cpu.zf { pc = 0x12003361; continue; }
  pc = 0x120032c5; continue;
 }
 0x120032c5 => {
  { let v: u32 = cpu.edi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.ebx.wrapping_mul(1)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x3u32); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) & 0xfcu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.push(0x120032d5); f_12003a80(cpu);
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x120032f6; continue;
 }
 0x120032f6 => {
  { cpu.sub32(cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)), cpu.edi); }
  if cpu.zf { pc = 0x12003361; continue; }
  pc = 0x120032fb; continue;
 }
 0x120032fb => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x12004094u32); cpu.push(0x12003310); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12003361; continue; }
  pc = 0x12003314; continue;
 }
 0x12003314 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x1200409cu32); cpu.push(0x12003326); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.esi, cpu.edi); }
  if cpu.zf { pc = 0x12003361; continue; }
  pc = 0x1200332f; continue;
 }
 0x1200332f => {
  { cpu.and8(cpu.r8(0xdu32.wrapping_add(cpu.ebp)), 0x4u8); }
  if cpu.zf { pc = 0x12003375; continue; }
  pc = 0x12003335; continue;
 }
 0x12003335 => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.ebp)), cpu.edi); }
  if cpu.zf { pc = 0x120033f0; continue; }
  pc = 0x1200333e; continue;
 }
 0x1200333e => {
  { cpu.sub32(cpu.esi, cpu.r32(0x1cu32.wrapping_add(cpu.ebp))); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x12003361; continue; }
  pc = 0x12003343; continue;
 }
 0x12003343 => {
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x1200409cu32); cpu.push(0x12003359); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x120033f0; continue; }
  pc = 0x12003361; continue;
 }
 0x12003361 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x12003363; continue;
 }
 0x12003363 => {
  { let v: u32 = 0xffffffc8u32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12003375 => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x3u32); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) & 0xfcu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.push(0x12003389); f_12003a80(cpu);
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esp; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x120033a9; continue;
 }
 0x120033a9 => {
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if cpu.zf { pc = 0x12003361; continue; }
  pc = 0x120033ad; continue;
 }
 0x120033ad => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x1200409cu32); cpu.push(0x120033c1); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12003361; continue; }
  pc = 0x120033c5; continue;
 }
 0x120033c5 => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.ebp)), cpu.edi); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.zf { pc = 0x120033d0; continue; }
  pc = 0x120033cc; continue;
 }
 0x120033cc => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  pc = 0x120033d6; continue;
 }
 0x120033d0 => {
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  pc = 0x120033d6; continue;
 }
 0x120033d6 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x220u32; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x12004048u32); cpu.push(0x120033e6); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.edi); }
  if cpu.zf { pc = 0x12003361; continue; }
  pc = 0x120033f0; continue;
 }
 0x120033f0 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x12003363; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120032e3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120032e3); }
 let mut pc: u32 = 0x120032e3;
 loop { match pc {
 0x120032e3 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120032e7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120032e7); }
 let mut pc: u32 = 0x120032e7;
 loop { match pc {
 0x120032e7 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.esp = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)), cpu.edi); }
  if cpu.zf { pc = 0x12003361; continue; }
  pc = 0x120032fb; continue;
 }
 0x120032fb => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x12004094u32); cpu.push(0x12003310); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12003361; continue; }
  pc = 0x12003314; continue;
 }
 0x12003314 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x1200409cu32); cpu.push(0x12003326); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.esi, cpu.edi); }
  if cpu.zf { pc = 0x12003361; continue; }
  pc = 0x1200332f; continue;
 }
 0x1200332f => {
  { cpu.and8(cpu.r8(0xdu32.wrapping_add(cpu.ebp)), 0x4u8); }
  if cpu.zf { pc = 0x12003375; continue; }
  pc = 0x12003335; continue;
 }
 0x12003335 => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.ebp)), cpu.edi); }
  if cpu.zf { pc = 0x120033f0; continue; }
  pc = 0x1200333e; continue;
 }
 0x1200333e => {
  { cpu.sub32(cpu.esi, cpu.r32(0x1cu32.wrapping_add(cpu.ebp))); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x12003361; continue; }
  pc = 0x12003343; continue;
 }
 0x12003343 => {
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x1200409cu32); cpu.push(0x12003359); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x120033f0; continue; }
  pc = 0x12003361; continue;
 }
 0x12003361 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x12003363; continue;
 }
 0x12003363 => {
  { let v: u32 = 0xffffffc8u32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12003375 => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x3u32); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) & 0xfcu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.push(0x12003389); f_12003a80(cpu);
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esp; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x120033a9; continue;
 }
 0x120033a9 => {
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if cpu.zf { pc = 0x12003361; continue; }
  pc = 0x120033ad; continue;
 }
 0x120033ad => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x1200409cu32); cpu.push(0x120033c1); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12003361; continue; }
  pc = 0x120033c5; continue;
 }
 0x120033c5 => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.ebp)), cpu.edi); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.zf { pc = 0x120033d0; continue; }
  pc = 0x120033cc; continue;
 }
 0x120033cc => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  pc = 0x120033d6; continue;
 }
 0x120033d0 => {
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  pc = 0x120033d6; continue;
 }
 0x120033d6 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x220u32; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x12004048u32); cpu.push(0x120033e6); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.edi); }
  if cpu.zf { pc = 0x12003361; continue; }
  pc = 0x120033f0; continue;
 }
 0x120033f0 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x12003363; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12003397(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12003397); }
 let mut pc: u32 = 0x12003397;
 loop { match pc {
 0x12003397 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1200339b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1200339b); }
 let mut pc: u32 = 0x1200339b;
 loop { match pc {
 0x12003361 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x12003363; continue;
 }
 0x12003363 => {
  { let v: u32 = 0xffffffc8u32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1200339b => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.esp = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if cpu.zf { pc = 0x12003361; continue; }
  pc = 0x120033ad; continue;
 }
 0x120033ad => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x1200409cu32); cpu.push(0x120033c1); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12003361; continue; }
  pc = 0x120033c5; continue;
 }
 0x120033c5 => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.ebp)), cpu.edi); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.zf { pc = 0x120033d0; continue; }
  pc = 0x120033cc; continue;
 }
 0x120033cc => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  pc = 0x120033d6; continue;
 }
 0x120033d0 => {
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  pc = 0x120033d6; continue;
 }
 0x120033d6 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x220u32; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x12004048u32); cpu.push(0x120033e6); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.edi); }
  if cpu.zf { pc = 0x12003361; continue; }
  pc = 0x120033f0; continue;
 }
 0x120033f0 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x12003363; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120033f7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120033f7); }
 let mut pc: u32 = 0x120033f7;
 loop { match pc {
 0x120033f7 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.edx); cpu.ecx = v; }
  if cpu.zf { pc = 0x12003414; continue; }
  pc = 0x12003407; continue;
 }
 0x12003407 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); }
  if cpu.zf { pc = 0x12003414; continue; }
  pc = 0x1200340c; continue;
 }
 0x1200340c => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x12003407; continue; }
  pc = 0x12003414; continue;
 }
 0x12003414 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  if !cpu.zf { pc = 0x1200341f; continue; }
  pc = 0x1200341a; continue;
 }
 0x1200341a => {
  { let v: u32 = cpu.sub32(cpu.eax, cpu.r32(0x4u32.wrapping_add(cpu.esp))); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1200341f => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12003422(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12003422); }
 let mut pc: u32 = 0x12003422;
 loop { match pc {
 0x12003422 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x12004400u32; cpu.push(v); }
  { let v = 0x120039a0u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x12005564u32); cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if !cpu.zf { pc = 0x12003491; continue; }
  pc = 0x12003453; continue;
 }
 0x12003453 => {
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x120043e0u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x120040a4u32); cpu.push(0x12003467); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1200346f; continue; }
  pc = 0x1200346b; continue;
 }
 0x1200346b => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x1200348c; continue;
 }
 0x1200346f => {
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x120043dcu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x120040a0u32); cpu.push(0x12003481); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12003557; continue; }
  pc = 0x12003489; continue;
 }
 0x12003489 => {
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x1200348c; continue;
 }
 0x1200348c => {
  { let v: u32 = cpu.eax; cpu.w32(0x12005564u32, v); }
  pc = 0x12003491; continue;
 }
 0x12003491 => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x120034ba; continue; }
  pc = 0x12003496; continue;
 }
 0x12003496 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if !cpu.zf { pc = 0x120034a2; continue; }
  pc = 0x1200349d; continue;
 }
 0x1200349d => {
  { let v: u32 = cpu.r32(0x12005548u32); cpu.eax = v; }
  pc = 0x120034a2; continue;
 }
 0x120034a2 => {
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x120040a0u32); cpu.push(0x120034b5); cpu.call(t);
  pc = 0x12003559; continue;
 }
 0x120034ba => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x12003557; continue; }
  pc = 0x120034c3; continue;
 }
 0x120034c3 => {
  { cpu.sub32(cpu.r32(0x18u32.wrapping_add(cpu.ebp)), cpu.ebx); }
  if !cpu.zf { pc = 0x120034d0; continue; }
  pc = 0x120034c8; continue;
 }
 0x120034c8 => {
  { let v: u32 = cpu.r32(0x12005558u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.ebp), v); }
  pc = 0x120034d0; continue;
 }
 0x120034d0 => {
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
  let t = cpu.r32(0x12004094u32); cpu.push(0x120034ed); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x12003557; continue; }
  pc = 0x120034f4; continue;
 }
 0x120034f4 => {
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x3u32); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) & 0xfcu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.push(0x12003506); f_12003a80(cpu);
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esp; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x12003516); f_12003160(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x12003526; continue;
 }
 0x12003526 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x12003557; continue; }
  pc = 0x1200352e; continue;
 }
 0x1200352e => {
  { let v = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x12004094u32); cpu.push(0x12003543); cpu.call(t);
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x12003557; continue; }
  pc = 0x12003547; continue;
 }
 0x12003547 => {
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x120040a4u32); cpu.push(0x12003555); cpu.call(t);
  pc = 0x12003559; continue;
 }
 0x12003557 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x12003559; continue;
 }
 0x12003559 => {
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
pub fn f_1200351b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1200351b); }
 let mut pc: u32 = 0x1200351b;
 loop { match pc {
 0x1200351b => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1200351f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1200351f); }
 let mut pc: u32 = 0x1200351f;
 loop { match pc {
 0x1200351f => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.esp = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x12003557; continue; }
  pc = 0x1200352e; continue;
 }
 0x1200352e => {
  { let v = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x12004094u32); cpu.push(0x12003543); cpu.call(t);
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x12003557; continue; }
  pc = 0x12003547; continue;
 }
 0x12003547 => {
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x120040a4u32); cpu.push(0x12003555); cpu.call(t);
  pc = 0x12003559; continue;
 }
 0x12003557 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x12003559; continue;
 }
 0x12003559 => {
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
pub fn f_12003570(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12003570); }
 let mut pc: u32 = 0x12003570;
 loop { match pc {
 0x12003570 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { cpu.sub32(cpu.edi, cpu.esi); }
  if (cpu.cf || cpu.zf) { pc = 0x12003590; continue; }
  pc = 0x12003588; continue;
 }
 0x12003588 => {
  { cpu.sub32(cpu.edi, cpu.eax); }
  if cpu.cf { pc = 0x12003708; continue; }
  pc = 0x12003590; continue;
 }
 0x12003590 => {
  { cpu.and32(cpu.edi, 0x3u32); }
  if !cpu.zf { pc = 0x120035ac; continue; }
  pc = 0x12003598; continue;
 }
 0x12003598 => {
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx & 0x3u32; cpu.edx = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x120035cc; continue; }
  pc = 0x120035a3; continue;
 }
 0x120035a3 => {
  { cpu.movs(4, true); }
  pc = cpu.r32(0x120036b8u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x120035ac => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = 0x3u32; cpu.edx = v; }
  { let v: u32 = cpu.sub32(cpu.ecx, 0x4u32); cpu.ecx = v; }
  if cpu.cf { pc = 0x120035c4; continue; }
  pc = 0x120035b8; continue;
 }
 0x120035b8 => {
  { let v: u32 = cpu.eax & 0x3u32; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.eax); cpu.ecx = v; }
  pc = cpu.r32(0x120035d0u32.wrapping_add(cpu.eax.wrapping_mul(4))); continue;
 }
 0x120035c4 => {
  pc = cpu.r32(0x120036c8u32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x120035cc => {
  pc = cpu.r32(0x1200364cu32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x120035e0 => {
  { let v: u32 = cpu.edx & cpu.ecx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.esi.wrapping_add(0x3u32); cpu.esi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x3u32); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x120035cc; continue; }
  pc = 0x12003600; continue;
 }
 0x12003600 => {
  { cpu.movs(4, true); }
  pc = cpu.r32(0x120036b8u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x1200360c => {
  { let v: u32 = cpu.edx & cpu.ecx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x2u32); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x120035cc; continue; }
  pc = 0x12003626; continue;
 }
 0x12003626 => {
  { cpu.movs(4, true); }
  pc = cpu.r32(0x120036b8u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x12003630 => {
  { let v: u32 = cpu.edx & cpu.ecx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x120035cc; continue; }
  pc = 0x12003640; continue;
 }
 0x12003640 => {
  { cpu.movs(4, true); }
  pc = cpu.r32(0x120036b8u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x1200366c => {
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe4u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x12003674; continue;
 }
 0x12003674 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1200367c; continue;
 }
 0x1200367c => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffecu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x12003684; continue;
 }
 0x12003684 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1200368c; continue;
 }
 0x1200368c => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x12003694; continue;
 }
 0x12003694 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1200369c; continue;
 }
 0x1200369c => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.edi, cpu.eax); cpu.edi = v; }
  pc = 0x120036af; continue;
 }
 0x120036af => {
  pc = cpu.r32(0x120036b8u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x120036c8 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x120036d0 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x120036dc => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x120036f0 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12003708 => {
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.esi = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.edi.wrapping_mul(1)); cpu.edi = v; }
  { cpu.and32(cpu.edi, 0x3u32); }
  if !cpu.zf { pc = 0x1200373c; continue; }
  pc = 0x12003718; continue;
 }
 0x12003718 => {
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx & 0x3u32; cpu.edx = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x12003730; continue; }
  pc = 0x12003723; continue;
 }
 0x12003723 => {
  { cpu.df = true; }
  { cpu.movs(4, true); }
  { cpu.df = false; }
  pc = cpu.r32(0x12003850u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x12003730 => {
  { let v: u32 = cpu.neg32(cpu.ecx); cpu.ecx = v; }
  pc = cpu.r32(0x12003800u32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x1200373c => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = 0x3u32; cpu.edx = v; }
  { cpu.sub32(cpu.ecx, 0x4u32); }
  if cpu.cf { pc = 0x12003754; continue; }
  pc = 0x12003748; continue;
 }
 0x12003748 => {
  { let v: u32 = cpu.eax & 0x3u32; cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.ecx, cpu.eax); cpu.ecx = v; }
  pc = cpu.r32(0x12003758u32.wrapping_add(cpu.eax.wrapping_mul(4))); continue;
 }
 0x12003754 => {
  pc = cpu.r32(0x12003850u32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x12003768 => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & cpu.ecx; cpu.edx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x12003730; continue; }
  pc = 0x1200377a; continue;
 }
 0x1200377a => {
  { cpu.df = true; }
  { cpu.movs(4, true); }
  { cpu.df = false; }
  pc = cpu.r32(0x12003850u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x12003788 => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & cpu.ecx; cpu.edx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.esi.wrapping_sub(0x2u32); cpu.esi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(0x2u32); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x12003730; continue; }
  pc = 0x120037a4; continue;
 }
 0x120037a4 => {
  { cpu.df = true; }
  { cpu.movs(4, true); }
  { cpu.df = false; }
  pc = cpu.r32(0x12003850u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x120037b0 => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & cpu.ecx; cpu.edx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.esi.wrapping_sub(0x3u32); cpu.esi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(0x3u32); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x12003730; continue; }
  pc = 0x120037d6; continue;
 }
 0x120037d6 => {
  { cpu.df = true; }
  { cpu.movs(4, true); }
  { cpu.df = false; }
  pc = cpu.r32(0x12003850u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x12003804 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1200380c; continue;
 }
 0x1200380c => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x12003814; continue;
 }
 0x12003814 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1200381c; continue;
 }
 0x1200381c => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x12003824; continue;
 }
 0x12003824 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1200382c; continue;
 }
 0x1200382c => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x12003834; continue;
 }
 0x12003834 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.edi, cpu.eax); cpu.edi = v; }
  pc = 0x12003847; continue;
 }
 0x12003847 => {
  pc = cpu.r32(0x12003850u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x12003860 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12003868 => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12003878 => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1200388c => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120035d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120035d0); }
 let mut pc: u32 = 0x120035d0;
 loop { match pc {
 0x120035cc => {
  pc = cpu.r32(0x1200364cu32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x120035d0 => {
  { let v: u8 = cpu.add8(cpu.r8(0x0u32.wrapping_add(cpu.edx)), (cpu.edx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  {  }
  if { cpu.ecx = cpu.ecx.wrapping_sub(1); cpu.ecx != 0 && !cpu.zf } { pc = 0x1200360b; continue; }
  pc = 0x120035d6; continue;
 }
 0x120035d6 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)).wrapping_add((cpu.edx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = (cpu.eax as u8) | 0x36u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)).wrapping_add((cpu.edx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) ^ ((cpu.edx >> 8) as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)).wrapping_add((cpu.edx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.edx & cpu.ecx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.esi.wrapping_add(0x3u32); cpu.esi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x3u32); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x120035cc; continue; }
  pc = 0x12003600; continue;
 }
 0x12003600 => {
  { cpu.movs(4, true); }
  pc = cpu.r32(0x120036b8u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x1200360b => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ebx)).wrapping_add(((cpu.eax >> 8) as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ror32(cpu.r32(0x8a078806u32.wrapping_add(cpu.edx)), 1u32); cpu.w32(0x8a078806u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.eax); cpu.ecx = v; }
  cpu.call(0x1347be1d); return;
 }
 0x1200366c => {
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe4u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x12003674; continue;
 }
 0x12003674 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1200367c; continue;
 }
 0x1200367c => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffecu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x12003684; continue;
 }
 0x12003684 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1200368c; continue;
 }
 0x1200368c => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x12003694; continue;
 }
 0x12003694 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1200369c; continue;
 }
 0x1200369c => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.edi, cpu.eax); cpu.edi = v; }
  pc = 0x120036af; continue;
 }
 0x120036af => {
  pc = cpu.r32(0x120036b8u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x120036c8 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x120036d0 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x120036dc => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x120036f0 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1200364c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1200364c); }
 let mut pc: u32 = 0x1200364c;
 loop { match pc {
 0x1200364c => {
  { cpu.scas(4, 0); }
  { let v: u8 = cpu.add8(cpu.r8(0x0u32.wrapping_add(cpu.edx)), (cpu.edx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v = cpu.flags(); cpu.push(v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)).wrapping_add((cpu.edx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let a = cpu.esp; let b = cpu.eax; { let v: u32 = b; cpu.esp = v; } { let v: u32 = a; cpu.eax = v; } }
  { let v: u8 = cpu.add8(cpu.r8(0x0u32.wrapping_add(cpu.edx)), (cpu.edx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  cpu.call(0x12003658); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120036b8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120036b8); }
 let mut pc: u32 = 0x120036b8;
 loop { match pc {
 0x120036b8 => {
  cpu.unimplemented(0x120036b8, "Enter");
  { let v: u8 = cpu.shl8(cpu.r8(0x0u32.wrapping_add(cpu.esi)), 1u32); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)).wrapping_add((cpu.edx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v = cpu.st(0) / cpu.rf64(0x0u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)).wrapping_add((cpu.edx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.add8(cpu.r8(0x0u32.wrapping_add(cpu.edx)), (cpu.edx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12003758(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12003758); }
 let mut pc: u32 = 0x12003758;
 loop { match pc {
 0x12003730 => {
  { let v: u32 = cpu.neg32(cpu.ecx); cpu.ecx = v; }
  pc = cpu.r32(0x12003800u32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x12003758 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); }
  { let v: u8 = cpu.adc8((cpu.edx as u8), cpu.r8(0x12003768u32.wrapping_add(cpu.eax))); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = ((cpu.edx >> 8) as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)).wrapping_add((cpu.edx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = 0x37u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)).wrapping_add((cpu.edx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & cpu.ecx; cpu.edx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x12003730; continue; }
  pc = 0x1200377a; continue;
 }
 0x1200377a => {
  { cpu.df = true; }
  { cpu.movs(4, true); }
  { cpu.df = false; }
  pc = cpu.r32(0x12003850u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x12003804 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1200380c; continue;
 }
 0x1200380c => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x12003814; continue;
 }
 0x12003814 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1200381c; continue;
 }
 0x1200381c => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x12003824; continue;
 }
 0x12003824 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1200382c; continue;
 }
 0x1200382c => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x12003834; continue;
 }
 0x12003834 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.edi, cpu.eax); cpu.edi = v; }
  pc = 0x12003847; continue;
 }
 0x12003847 => {
  pc = cpu.r32(0x12003850u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x12003860 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12003868 => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12003878 => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1200388c => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12003800(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12003800); }
 let mut pc: u32 = 0x12003800;
 loop { match pc {
 0x12003800 => {
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); }
  { let v: u8 = cpu.adc8((cpu.ecx as u8), cpu.r8(0x891c8e44u32.wrapping_add(cpu.ebx))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  cpu.call(0x1200380a); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12003850(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12003850); }
 let mut pc: u32 = 0x12003850;
 loop { match pc {
 0x12003850 => {
  { cpu.pushad(); }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); }
  { let v: u8 = cpu.adc8(((cpu.ecx >> 8) as u8), cpu.r8(0x38u32.wrapping_add(cpu.eax))); cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u8 = cpu.add8(cpu.r8(0x0u32.wrapping_add(cpu.edx)), (cpu.edx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  if cpu.sf { pc = 0x12003892; continue; }
  pc = 0x1200385a; continue;
 }
 0x1200385a => {
  { let v: u8 = cpu.add8(cpu.r8(0x0u32.wrapping_add(cpu.edx)), (cpu.edx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  cpu.call(0x1200385c); return;
 }
 0x12003892 => {
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120038a8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120038a8); }
 let mut pc: u32 = 0x120038a8;
 loop { match pc {
 0x120038a8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x120038c0u32; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x120038c0); f_12003ab0(cpu);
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
pub fn f_120038c8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120038c8); }
 let mut pc: u32 = 0x120038c8;
 loop { match pc {
 0x120038c8 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.r32(0x4u32.wrapping_add(cpu.ecx)), 0x6u32); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  if cpu.zf { pc = 0x120038e9; continue; }
  pc = 0x120038da; continue;
 }
 0x120038da => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x3u32; cpu.eax = v; }
  pc = 0x120038e9; continue;
 }
 0x120038e9 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120038ea(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120038ea); }
 let mut pc: u32 = 0x120038ea;
 loop { match pc {
 0x120038ea => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0xfffffffeu32; cpu.push(v); }
  { let v = 0x120038c8u32; cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  pc = 0x12003907; continue;
 }
 0x12003907 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0xffffffffu32); }
  if cpu.zf { pc = 0x12003944; continue; }
  pc = 0x12003916; continue;
 }
 0x12003916 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x24u32.wrapping_add(cpu.esp))); }
  if cpu.zf { pc = 0x12003944; continue; }
  pc = 0x1200391c; continue;
 }
 0x1200391c => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(2)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.ebx).wrapping_add(cpu.esi.wrapping_mul(4))), 0x0u32); }
  if !cpu.zf { pc = 0x12003942; continue; }
  pc = 0x12003930; continue;
 }
 0x12003930 => {
  { let v = 0x101u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.eax = v; }
  cpu.push(0x1200393e); f_1200397e(cpu);
  let t = cpu.r32(0x8u32.wrapping_add(cpu.ebx).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.push(0x12003942); cpu.call(t);
  pc = 0x12003942; continue;
 }
 0x12003942 => {
  pc = 0x12003907; continue;
 }
 0x12003944 => {
  { let v: u32 = cpu.pop(); cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1200397e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1200397e); }
 let mut pc: u32 = 0x1200397e;
 loop { match pc {
 0x1200397e => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x12005350u32; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120039a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120039a0); }
 let mut pc: u32 = 0x120039a0;
 loop { match pc {
 0x120039a0 => {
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
  if !cpu.zf { pc = 0x12003a40; continue; }
  pc = 0x120039be; continue;
 }
 0x120039be => {
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  pc = 0x120039d3; continue;
 }
 0x120039d3 => {
  { cpu.sub32(cpu.esi, 0xffffffffu32); }
  if cpu.zf { pc = 0x12003a39; continue; }
  pc = 0x120039d8; continue;
 }
 0x120039d8 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(2)); cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4))), 0x0u32); }
  if cpu.zf { pc = 0x12003a27; continue; }
  pc = 0x120039e2; continue;
 }
 0x120039e2 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebx); cpu.ebp = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.push(0x120039eb); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x12003a27; continue; }
  pc = 0x120039f4; continue;
 }
 0x120039f4 => {
  if cpu.sf { pc = 0x12003a32; continue; }
  pc = 0x120039f6; continue;
 }
 0x120039f6 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x120039ff); f_120038a8(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebx); cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x12003a0c); f_120038ea(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(2)); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  cpu.push(0x12003a1d); f_1200397e(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebx), v); }
  let t = cpu.r32(0x8u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.push(0x12003a27); cpu.call(t);
  pc = 0x12003a27; continue;
 }
 0x12003a27 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(2)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.esi = v; }
  pc = 0x120039d3; continue;
 }
 0x12003a32 => {
  { let v: u32 = 0x0u32; cpu.eax = v; }
  pc = 0x12003a55; continue;
 }
 0x12003a39 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x12003a55; continue;
 }
 0x12003a40 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebx); cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x12003a4c); f_120038ea(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x12003a55; continue;
 }
 0x12003a55 => {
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
pub fn f_12003a80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12003a80); }
 let mut pc: u32 = 0x12003a80;
 loop { match pc {
 0x12003a80 => {
  { let v = cpu.ecx; cpu.push(v); }
  { cpu.sub32(cpu.eax, 0x1000u32); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  if cpu.cf { pc = 0x12003aa0; continue; }
  pc = 0x12003a8c; continue;
 }
 0x12003a8c => {
  { let v: u32 = cpu.ecx.wrapping_sub(0x1000u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(0x1000u32); cpu.eax = v; }
  { cpu.and32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), cpu.eax); }
  { cpu.sub32(cpu.eax, 0x1000u32); }
  if !cpu.cf { pc = 0x12003a8c; continue; }
  pc = 0x12003aa0; continue;
 }
 0x12003aa0 => {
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
pub fn f_12003ab0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12003ab0); }
 let mut pc: u32 = 0x12003ab0;
 loop { match pc {
 0x12003ab0 => {
  pc = cpu.r32(0x120040a8u32); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120038c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120038c0); }
 let mut pc: u32 = 0x120038c0;
 loop { match pc {
 0x120038c0 => {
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
