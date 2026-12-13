#![allow(warnings)]
use recomp_runtime::Cpu;
use super::*;

pub fn f_00468ffd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x468ffd); }
 let mut pc: u32 = 0x468ffd;
 loop { match pc {
 0x468ffd => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x469005); f_00469019(cpu);
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.esp)), 0x1u8); }
  if cpu.zf { pc = 0x469013; continue; }
  pc = 0x46900c; continue;
 }
 0x46900c => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x469012); f_0046a161(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x469013; continue;
 }
 0x469013 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469019(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469019); }
 let mut pc: u32 = 0x469019;
 loop { match pc {
 0x469019 => {
  { let v: u32 = 0x4783e4u32; cpu.eax = v; }
  cpu.push(0x469023); f_0046cc68(cpu);
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x47bc68u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0x30u32.wrapping_add(cpu.esi)), 0x0u32); }
  if (cpu.sf == cpu.of) { pc = 0x469044; continue; }
  pc = 0x46903a; continue;
 }
 0x46903a => {
  { let v: u32 = 0x34u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x469043); f_00468b2a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x469044; continue;
 }
 0x469044 => {
  { cpu.sub32(cpu.r32(0x50u32.wrapping_add(cpu.esi)), 0x0u32); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  if cpu.zf { pc = 0x469053; continue; }
  pc = 0x46904c; continue;
 }
 0x46904c => {
  cpu.push(0x469051); f_00469070(cpu);
  pc = 0x469058; continue;
 }
 0x469053 => {
  cpu.push(0x469058); f_0046923a(cpu);
  pc = 0x469058; continue;
 }
 0x469058 => {
  { let v: u32 = cpu.or32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0xffffffffu32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x469063); f_00469949(cpu);
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469070(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469070); }
 let mut pc: u32 = 0x469070;
 loop { match pc {
 0x469070 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.sub32(cpu.r32(0x4cu32.wrapping_add(cpu.esi)), 0xffffffffu32); }
  if cpu.zf { pc = 0x4690ce; continue; }
  pc = 0x46907a; continue;
 }
 0x46907a => {
  { cpu.sub32(cpu.r32(0x30u32.wrapping_add(cpu.esi)), 0x0u32); }
  if (cpu.sf == cpu.of) { pc = 0x46908a; continue; }
  pc = 0x469080; continue;
 }
 0x469080 => {
  { let v: u32 = 0x34u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x469089); f_00468b2a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x46908a; continue;
 }
 0x46908a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.push(0x469091); cpu.call(t);
  { let v = cpu.r32(0x4cu32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  cpu.push(0x46909b); f_0046a517(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x4690be; continue; }
  pc = 0x4690a1; continue;
 }
 0x4690a1 => {
  { cpu.sub32(cpu.edi, 0xffffffffu32); }
  if cpu.zf { pc = 0x4690be; continue; }
  pc = 0x4690a6; continue;
 }
 0x4690a6 => {
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.esi)) | 0xffffffffu32; cpu.w32(0x4cu32.wrapping_add(cpu.esi), v); }
  { cpu.sub32(cpu.r32(0x30u32.wrapping_add(cpu.esi)), 0x0u32); }
  if (cpu.sf == cpu.of) { pc = 0x4690ba; continue; }
  pc = 0x4690b0; continue;
 }
 0x4690b0 => {
  { let v: u32 = 0x34u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4690b9); f_00468b35(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4690ba; continue;
 }
 0x4690ba => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x4690d0; continue;
 }
 0x4690be => {
  { cpu.sub32(cpu.r32(0x30u32.wrapping_add(cpu.esi)), 0x0u32); }
  if (cpu.sf == cpu.of) { pc = 0x4690ce; continue; }
  pc = 0x4690c4; continue;
 }
 0x4690c4 => {
  { let v: u32 = cpu.esi.wrapping_add(0x34u32); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4690cd); f_00468b35(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4690ce; continue;
 }
 0x4690ce => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x4690d0; continue;
 }
 0x4690d0 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004690d3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4690d3); }
 let mut pc: u32 = 0x4690d3;
 loop { match pc {
 0x4690d3 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x4690dc); f_00469ab1(cpu);
  { let v: u32 = cpu.edi | 0xffffffffu32; cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x469140; continue; }
  pc = 0x4690e3; continue;
 }
 0x4690e3 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x4690ea); f_0046923a(cpu);
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x469140; continue; }
  pc = 0x4690ee; continue;
 }
 0x4690ee => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x469104; continue; }
  pc = 0x4690f5; continue;
 }
 0x4690f5 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  pc = 0x469104; continue;
 }
 0x469104 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.esp)), cpu.edi); }
  if cpu.zf { pc = 0x469121; continue; }
  pc = 0x46910a; continue;
 }
 0x46910a => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x469129; continue; }
  pc = 0x46910e; continue;
 }
 0x46910e => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x20u32.wrapping_add(cpu.esi))); }
  if !cpu.cf { pc = 0x469129; continue; }
  pc = 0x469116; continue;
 }
 0x469116 => {
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x469121); f_00469144(cpu);
  pc = 0x469121; continue;
 }
 0x469121 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x469124; continue;
 }
 0x469124 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x469129 => {
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x4cu32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x469138); f_0046cfca(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if cpu.zf { pc = 0x469121; continue; }
  pc = 0x469140; continue;
 }
 0x469140 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x469124; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469144(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469144); }
 let mut pc: u32 = 0x469144;
 loop { match pc {
 0x469144 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x20u32.wrapping_add(cpu.ecx))); }
  if !cpu.cf { pc = 0x46915a; continue; }
  pc = 0x46914c; continue;
 }
 0x46914c => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.esp)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0x1cu32.wrapping_add(cpu.ecx))); cpu.w32(0x1cu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = (cpu.edx as u8) as u32; cpu.eax = v; }
  pc = 0x469163; continue;
 }
 0x46915a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.push(v); }
  let t = cpu.r32(0x1cu32.wrapping_add(cpu.eax)); cpu.push(0x469163); cpu.call(t);
  pc = 0x469163; continue;
 }
 0x469163 => {
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469166(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469166); }
 let mut pc: u32 = 0x469166;
 loop { match pc {
 0x469166 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x469173); f_00468dc7(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46917f; continue; }
  pc = 0x469177; continue;
 }
 0x469177 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) as u32; cpu.eax = v; }
  pc = 0x4691f2; continue;
 }
 0x46917f => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x469186); f_00469ab1(cpu);
  { let v: u32 = cpu.edi | 0xffffffffu32; cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x4691da; continue; }
  pc = 0x46918d; continue;
 }
 0x46918d => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x469194); f_0046923a(cpu);
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x4691da; continue; }
  pc = 0x469198; continue;
 }
 0x469198 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esi)), 0x0u32); }
  if cpu.zf { pc = 0x4691b9; continue; }
  pc = 0x46919e; continue;
 }
 0x46919e => {
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x4cu32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x4691ac); f_0046d1ba(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4691da; continue; }
  pc = 0x4691b3; continue;
 }
 0x4691b3 => {
  { let v: u32 = cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  pc = 0x4691f2; continue;
 }
 0x4691b9 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (cpu.cf || cpu.zf) { pc = 0x4691c7; continue; }
  pc = 0x4691c3; continue;
 }
 0x4691c3 => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ecx); cpu.eax = v; }
  pc = 0x4691c9; continue;
 }
 0x4691c7 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x4691c9; continue;
 }
 0x4691c9 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.r32(0x4cu32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x4691d3); f_0046d1ba(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4691de; continue; }
  pc = 0x4691da; continue;
 }
 0x4691da => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x4691f2; continue;
 }
 0x4691de => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.add32(cpu.eax, cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x24u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x28u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x2cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)) as u32; cpu.eax = v; }
  pc = 0x4691f2; continue;
 }
 0x4691f2 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004691f6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4691f6); }
 let mut pc: u32 = 0x4691f6;
 loop { match pc {
 0x4691f6 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  if cpu.zf { pc = 0x469211; continue; }
  pc = 0x469204; continue;
 }
 0x469204 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x46920e; continue; }
  pc = 0x469207; continue;
 }
 0x469207 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x469232; continue; }
  pc = 0x46920a; continue;
 }
 0x46920a => {
  { let v = 0x2u32; cpu.push(v); }
  pc = 0x469210; continue;
 }
 0x46920e => {
  { let v = 0x1u32; cpu.push(v); }
  pc = 0x469210; continue;
 }
 0x469210 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x469211; continue;
 }
 0x469211 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x469218); f_0046923a(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x469232; continue; }
  pc = 0x46921d; continue;
 }
 0x46921d => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0x4cu32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x46922a); f_0046d3f8(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x469235; continue; }
  pc = 0x469232; continue;
 }
 0x469232 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x469235; continue;
 }
 0x469235 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046923a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46923a); }
 let mut pc: u32 = 0x46923a;
 loop { match pc {
 0x46923a => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.eax | 0xffffffffu32; cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if cpu.zf { pc = 0x469311; continue; }
  pc = 0x46924d; continue;
 }
 0x46924d => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esi)), cpu.ebx); }
  if !cpu.zf { pc = 0x46930f; continue; }
  pc = 0x469258; continue;
 }
 0x469258 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if cpu.cf { pc = 0x469266; continue; }
  pc = 0x469262; continue;
 }
 0x469262 => {
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  pc = 0x469268; continue;
 }
 0x469266 => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x469268; continue;
 }
 0x469268 => {
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x46929b; continue; }
  pc = 0x46926c; continue;
 }
 0x46926c => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x469274); f_0046cfca(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x46929b; continue; }
  pc = 0x46927b; continue;
 }
 0x46927b => {
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4692fb; continue; }
  pc = 0x46927f; continue;
 }
 0x46927f => {
  { cpu.sub32(cpu.r32(0x20u32.wrapping_add(cpu.esi)), cpu.ebx); }
  if cpu.zf { pc = 0x469287; continue; }
  pc = 0x469284; continue;
 }
 0x469284 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi)).wrapping_sub(cpu.eax); cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  pc = 0x469287; continue;
 }
 0x469287 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x469296); f_0046b170(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x4692fb; continue;
 }
 0x46929b => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x4692ab); f_00468dc7(cpu);
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x469302; continue; }
  pc = 0x4692af; continue;
 }
 0x4692af => {
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.edi, 5u32); cpu.edi = v; }
  { let v: u32 = cpu.ecx & 0x1fu32; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x48ae20u32.wrapping_add(cpu.edi.wrapping_mul(4))); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ebx as u8), 0x80u8); }
  if cpu.zf { pc = 0x4692e8; continue; }
  pc = 0x4692cf; continue;
 }
 0x4692cf => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esi)); cpu.edi = v; }
  pc = 0x4692d5; continue;
 }
 0x4692d5 => {
  { cpu.sub32(cpu.ecx, cpu.edi); }
  if !cpu.cf { pc = 0x4692e2; continue; }
  pc = 0x4692d9; continue;
 }
 0x4692d9 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), 0xau8); }
  if !cpu.zf { pc = 0x4692df; continue; }
  pc = 0x4692de; continue;
 }
 0x4692de => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x4692df; continue;
 }
 0x4692df => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  pc = 0x4692d5; continue;
 }
 0x4692e2 => {
  { cpu.and8((cpu.ebx as u8), 0x2u8); }
  if cpu.zf { pc = 0x4692e8; continue; }
  pc = 0x4692e7; continue;
 }
 0x4692e7 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x4692e8; continue;
 }
 0x4692e8 => {
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x4692f3); f_0046d3f8(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x469300; continue; }
  pc = 0x4692fb; continue;
 }
 0x4692fb => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x469311; continue;
 }
 0x469300 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x469302; continue;
 }
 0x469302 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)) | 0xffffffffu32; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x24u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x28u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x2cu32.wrapping_add(cpu.esi), v); }
  pc = 0x46930f; continue;
 }
 0x46930f => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x469311; continue;
 }
 0x469311 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469315(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469315); }
 let mut pc: u32 = 0x469315;
 loop { match pc {
 0x469315 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x4cu32.wrapping_add(cpu.esi)), 0xffffffffu32); }
  if cpu.zf { pc = 0x469328; continue; }
  pc = 0x46931e; continue;
 }
 0x46931e => {
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.esi)), 0x0u32); }
  if cpu.zf { pc = 0x469328; continue; }
  pc = 0x469324; continue;
 }
 0x469324 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x469375; continue;
 }
 0x469328 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x46936a; continue; }
  pc = 0x469332; continue;
 }
 0x469332 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x46936a; continue; }
  pc = 0x46933a; continue;
 }
 0x46933a => {
  { cpu.sub32(cpu.r32(0x30u32.wrapping_add(cpu.esi)), 0x0u32); }
  if (cpu.sf == cpu.of) { pc = 0x46934a; continue; }
  pc = 0x469340; continue;
 }
 0x469340 => {
  { let v: u32 = 0x34u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x469349); f_00468b2a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x46934a; continue;
 }
 0x46934a => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.ebx.wrapping_mul(1)); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x469358); f_00469afc(cpu);
  { cpu.sub32(cpu.r32(0x30u32.wrapping_add(cpu.esi)), 0x0u32); }
  if (cpu.sf == cpu.of) { pc = 0x469371; continue; }
  pc = 0x46935e; continue;
 }
 0x46935e => {
  { let v: u32 = 0x34u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x469367); f_00468b35(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x469371; continue;
 }
 0x46936a => {
  { let v: u32 = 0x1u32; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x469371; continue;
 }
 0x469371 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x469375; continue;
 }
 0x469375 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469379(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469379); }
 let mut pc: u32 = 0x469379;
 loop { match pc {
 0x469379 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.sub32(cpu.r32(0x4cu32.wrapping_add(cpu.esi)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x4694d3; continue; }
  pc = 0x46938b; continue;
 }
 0x46938b => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0x4000u32; cpu.eax = v; }
  { let v: u8 = (cpu.edx as u8) & 0x80u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.neg8((cpu.edx as u8)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.sbb32(cpu.edx, cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx & cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.ebp)), 0x20u8); }
  if !cpu.zf { pc = 0x4693a7; continue; }
  pc = 0x4693a4; continue;
 }
 0x4693a4 => {
  { let v: u8 = ((cpu.edx >> 8) as u8) | 0x1u8; cpu.edx = (cpu.edx & 0xffff00ff) | ((v as u32) << 8); }
  pc = 0x4693a7; continue;
 }
 0x4693a7 => {
  { let v = 0x40u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.ebp)), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x4693b2; continue; }
  pc = 0x4693af; continue;
 }
 0x4693af => {
  { let v: u8 = ((cpu.edx >> 8) as u8) | 0x4u8; cpu.edx = (cpu.edx & 0xffff00ff) | ((v as u32) << 8); }
  pc = 0x4693b2; continue;
 }
 0x4693b2 => {
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.ebp)), 0x8u8); }
  if cpu.zf { pc = 0x4693bf; continue; }
  pc = 0x4693b8; continue;
 }
 0x4693b8 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)) | 0x2u32; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx | 0x8u32; cpu.edx = v; }
  pc = 0x4693bf; continue;
 }
 0x4693bf => {
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.ebp)), 0x10u8); }
  { let v: u32 = 0x200u32; cpu.ebx = v; }
  if cpu.zf { pc = 0x4693d0; continue; }
  pc = 0x4693ca; continue;
 }
 0x4693ca => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)) | 0x2u32; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx | cpu.ebx; cpu.edx = v; }
  pc = 0x4693d0; continue;
 }
 0x4693d0 => {
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.ebp)), 0x2u8); }
  if cpu.zf { pc = 0x4693f2; continue; }
  pc = 0x4693d6; continue;
 }
 0x4693d6 => {
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.ebp)), 0x1u8); }
  if cpu.zf { pc = 0x4693e1; continue; }
  pc = 0x4693dc; continue;
 }
 0x4693dc => {
  { let v: u32 = cpu.edx | 0x2u32; cpu.edx = v; }
  pc = 0x4693e4; continue;
 }
 0x4693e1 => {
  { let v: u32 = cpu.edx | 0x1u32; cpu.edx = v; }
  pc = 0x4693e4; continue;
 }
 0x4693e4 => {
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.ebp)), 0x4du8); }
  if !cpu.zf { pc = 0x4693fc; continue; }
  pc = 0x4693ea; continue;
 }
 0x4693ea => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)) | 0x10u32; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx | cpu.ebx; cpu.edx = v; }
  pc = 0x4693fc; continue;
 }
 0x4693f2 => {
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.ebp)), 0x1u8); }
  if cpu.zf { pc = 0x4694d3; continue; }
  pc = 0x4693fc; continue;
 }
 0x4693fc => {
  { let v: u32 = cpu.r32(0x47bc50u32); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.edi | cpu.r32(0x47bc58u32); cpu.edi = v; }
  { let v: u32 = cpu.edi | cpu.r32(0x47bc54u32); cpu.edi = v; }
  { let v: u32 = cpu.and32(cpu.ecx, cpu.edi); cpu.ecx = v; }
  if cpu.zf { pc = 0x469444; continue; }
  pc = 0x469415; continue;
 }
 0x469415 => {
  { cpu.sub32(cpu.ecx, 0x800u32); }
  if cpu.zf { pc = 0x469441; continue; }
  pc = 0x46941d; continue;
 }
 0x46941d => {
  { cpu.sub32(cpu.ecx, 0xa00u32); }
  if cpu.zf { pc = 0x46943d; continue; }
  pc = 0x469425; continue;
 }
 0x469425 => {
  { cpu.sub32(cpu.ecx, 0xc00u32); }
  if cpu.zf { pc = 0x469439; continue; }
  pc = 0x46942d; continue;
 }
 0x46942d => {
  { cpu.sub32(cpu.ecx, 0xe00u32); }
  if !cpu.zf { pc = 0x469444; continue; }
  pc = 0x469435; continue;
 }
 0x469435 => {
  { let v = 0x40u32; cpu.push(v); }
  pc = 0x469443; continue;
 }
 0x469439 => {
  { let v = 0x30u32; cpu.push(v); }
  pc = 0x469443; continue;
 }
 0x46943d => {
  { let v = 0x20u32; cpu.push(v); }
  pc = 0x469443; continue;
 }
 0x469441 => {
  { let v = 0x10u32; cpu.push(v); }
  pc = 0x469443; continue;
 }
 0x469443 => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x469444; continue;
 }
 0x469444 => {
  { let v = 0x180u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469453); f_0046a8a1(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.eax; cpu.w32(0x4cu32.wrapping_add(cpu.esi), v); }
  if cpu.zf { pc = 0x4694d3; continue; }
  pc = 0x46945e; continue;
 }
 0x46945e => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.r32(0x30u32.wrapping_add(cpu.esi)), cpu.edi); }
  if (cpu.sf == cpu.of) { pc = 0x46946f; continue; }
  pc = 0x469465; continue;
 }
 0x469465 => {
  { let v: u32 = 0x34u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46946e); f_00468b2a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x46946f; continue;
 }
 0x46946f => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esi)), cpu.edi); }
  { let v: u32 = 0x1u32; cpu.w32(0x50u32.wrapping_add(cpu.esi), v); }
  if !cpu.zf { pc = 0x4694a5; continue; }
  pc = 0x46947b; continue;
 }
 0x46947b => {
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.esi)), cpu.edi); }
  if !cpu.zf { pc = 0x4694a5; continue; }
  pc = 0x469480; continue;
 }
 0x469480 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x469486); f_0046a2f0(cpu);
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x469494; continue; }
  pc = 0x46948b; continue;
 }
 0x46948b => {
  { let v: u32 = 0x1u32; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x4694a5; continue;
 }
 0x469494 => {
  { let v: u32 = 0x200u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x4694a5); f_00469afc(cpu);
  pc = 0x4694a5; continue;
 }
 0x4694a5 => {
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.ebp)), 0x4u8); }
  if cpu.zf { pc = 0x4694dc; continue; }
  pc = 0x4694ab; continue;
 }
 0x4694ab => {
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.push(0x4694b8); cpu.call(t);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x4694dc; continue; }
  pc = 0x4694bd; continue;
 }
 0x4694bd => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x4694c4); f_00469070(cpu);
  { cpu.sub32(cpu.r32(0x30u32.wrapping_add(cpu.esi)), cpu.edi); }
  if (cpu.sf == cpu.of) { pc = 0x4694d3; continue; }
  pc = 0x4694c9; continue;
 }
 0x4694c9 => {
  { let v: u32 = cpu.esi.wrapping_add(0x34u32); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4694d2); f_00468b35(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4694d3; continue;
 }
 0x4694d3 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x4694d5; continue;
 }
 0x4694d5 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 0x4694dc => {
  { cpu.sub32(cpu.r32(0x30u32.wrapping_add(cpu.esi)), cpu.edi); }
  if (cpu.sf == cpu.of) { pc = 0x4694eb; continue; }
  pc = 0x4694e1; continue;
 }
 0x4694e1 => {
  { let v: u32 = 0x34u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4694ea); f_00468b35(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4694eb; continue;
 }
 0x4694eb => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x4694d5; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004694ef(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4694ef); }
 let mut pc: u32 = 0x4694ef;
 loop { match pc {
 0x4694ef => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esi)), 0x0u32); }
  if cpu.zf { pc = 0x46950f; continue; }
  pc = 0x4694f8; continue;
 }
 0x4694f8 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.esi)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x469503; continue; }
  pc = 0x4694fe; continue;
 }
 0x4694fe => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  let t = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.push(0x469503); cpu.call(t);
  pc = 0x469503; continue;
 }
 0x469503 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.push(0x46950a); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46950f => {
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46951b; continue; }
  pc = 0x469516; continue;
 }
 0x469516 => {
  { cpu.sub32(cpu.r32(0x28u32.wrapping_add(cpu.esi)), cpu.eax); }
  if cpu.cf { pc = 0x469522; continue; }
  pc = 0x46951b; continue;
 }
 0x46951b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.push(0x469522); cpu.call(t);
  pc = 0x469522; continue;
 }
 0x469522 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x28u32.wrapping_add(cpu.esi))); cpu.w32(0x28u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x2cu32.wrapping_add(cpu.esi))); }
  if !cpu.cf { pc = 0x469532; continue; }
  pc = 0x46952d; continue;
 }
 0x46952d => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) as u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x469532 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.push(0x469539); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046953b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46953b); }
 let mut pc: u32 = 0x46953b;
 loop { match pc {
 0x46953b => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esi)), 0x0u32); }
  if cpu.zf { pc = 0x469557; continue; }
  pc = 0x469544; continue;
 }
 0x469544 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.esi)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x469551; continue; }
  pc = 0x46954a; continue;
 }
 0x46954a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  let t = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.push(0x46954f); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x469551 => {
  { let v: u32 = cpu.or32(cpu.r32(0xcu32.wrapping_add(cpu.esi)), 0xffffffffu32); cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x469557 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x2cu32.wrapping_add(cpu.esi))); }
  if cpu.cf { pc = 0x469566; continue; }
  pc = 0x46955f; continue;
 }
 0x46955f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.push(0x469566); cpu.call(t);
  pc = 0x469566; continue;
 }
 0x469566 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x2cu32.wrapping_add(cpu.esi))); }
  if !cpu.cf { pc = 0x469572; continue; }
  pc = 0x46956e; continue;
 }
 0x46956e => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.esi), v); }
  pc = 0x469572; continue;
 }
 0x469572 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469574(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469574); }
 let mut pc: u32 = 0x469574;
 loop { match pc {
 0x469574 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esi)), 0x0u32); }
  if cpu.zf { pc = 0x469590; continue; }
  pc = 0x46957d; continue;
 }
 0x46957d => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.esi)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x46958b; continue; }
  pc = 0x469583; continue;
 }
 0x469583 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  let t = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.push(0x469588); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x46958b; continue;
 }
 0x46958b => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x469590 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.push(0x469597); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469599(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469599); }
 let mut pc: u32 = 0x469599;
 loop { match pc {
 0x469599 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x34u32.wrapping_add(cpu.eax)), 0x0u32); }
  if (cpu.sf == cpu.of) { pc = 0x4695b3; continue; }
  pc = 0x4695a9; continue;
 }
 0x4695a9 => {
  { let v: u32 = cpu.eax.wrapping_add(0x38u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4695b2); f_00468b2a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4695b3; continue;
 }
 0x4695b3 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x30u32.wrapping_add(cpu.eax)), 0x0u32); }
  if (cpu.sf == cpu.of) { pc = 0x4695cc; continue; }
  pc = 0x4695c2; continue;
 }
 0x4695c2 => {
  { let v: u32 = cpu.eax.wrapping_add(0x34u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4695cb); f_00468b2a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4695cc; continue;
 }
 0x4695cc => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.push(0x4695da); cpu.call(t);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x4695ed; continue; }
  pc = 0x4695df; continue;
 }
 0x4695df => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))) | 0x2u32; cpu.w32(0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  pc = 0x4695ed; continue;
 }
 0x4695ed => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x30u32.wrapping_add(cpu.eax)), 0x0u32); }
  if (cpu.sf == cpu.of) { pc = 0x469606; continue; }
  pc = 0x4695fc; continue;
 }
 0x4695fc => {
  { let v: u32 = cpu.eax.wrapping_add(0x34u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x469605); f_00468b35(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x469606; continue;
 }
 0x469606 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x34u32.wrapping_add(cpu.eax)), 0x0u32); }
  if (cpu.sf == cpu.of) { pc = 0x46961d; continue; }
  pc = 0x469613; continue;
 }
 0x469613 => {
  { let v: u32 = cpu.add32(cpu.eax, 0x38u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46961c); f_00468b35(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x46961d; continue;
 }
 0x46961d => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469621(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469621); }
 let mut pc: u32 = 0x469621;
 loop { match pc {
 0x469621 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x1u32; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.eax = v; }
  { cpu.and8((cpu.eax as u8), 0x10u8); }
  if cpu.zf { pc = 0x46964d; continue; }
  pc = 0x469644; continue;
 }
 0x469644 => {
  { let v: u32 = 0xau32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x469666; continue;
 }
 0x46964d => {
  { cpu.and8((cpu.eax as u8), 0x40u8); }
  if cpu.zf { pc = 0x46965a; continue; }
  pc = 0x469651; continue;
 }
 0x469651 => {
  { let v: u32 = 0x10u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x469666; continue;
 }
 0x46965a => {
  { let v: u32 = (cpu.eax as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x20u32; cpu.eax = v; }
  { let v: u32 = cpu.shr32(cpu.eax, 2u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x469666; continue;
 }
 0x469666 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x46966e); f_00468ce6(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x469796; continue; }
  pc = 0x469676; continue;
 }
 0x469676 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = v; }
  cpu.push(0x469685); f_00469574(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x469687; continue;
 }
 0x469687 => {
  { cpu.sub32(cpu.ebx, 0xffffffffu32); }
  if cpu.zf { pc = 0x46972f; continue; }
  pc = 0x469690; continue;
 }
 0x469690 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if !cpu.zf { pc = 0x4696a5; continue; }
  pc = 0x469696; continue;
 }
 0x469696 => {
  { cpu.sub32(cpu.ebx, 0x2du32); }
  if cpu.zf { pc = 0x4696a0; continue; }
  pc = 0x46969b; continue;
 }
 0x46969b => {
  { cpu.sub32(cpu.ebx, 0x2bu32); }
  if !cpu.zf { pc = 0x4696a5; continue; }
  pc = 0x4696a0; continue;
 }
 0x4696a0 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4696ee; continue;
 }
 0x4696a5 => {
  { cpu.sub32(cpu.edi, cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); }
  if !cpu.zf { pc = 0x46971c; continue; }
  pc = 0x4696aa; continue;
 }
 0x4696aa => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub8(cpu.r8(0xffffffffu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(1))), 0x30u8); }
  if !cpu.zf { pc = 0x46971c; continue; }
  pc = 0x4696b4; continue;
 }
 0x4696b4 => {
  { cpu.sub32(cpu.ebx, 0x78u32); }
  if cpu.zf { pc = 0x4696be; continue; }
  pc = 0x4696b9; continue;
 }
 0x4696b9 => {
  { cpu.sub32(cpu.ebx, 0x58u32); }
  if !cpu.zf { pc = 0x4696c9; continue; }
  pc = 0x4696be; continue;
 }
 0x4696be => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), cpu.eax); }
  if cpu.zf { pc = 0x469710; continue; }
  pc = 0x4696c3; continue;
 }
 0x4696c3 => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x10u32); }
  if cpu.zf { pc = 0x469710; continue; }
  pc = 0x4696c9; continue;
 }
 0x4696c9 => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), cpu.eax); }
  if !cpu.zf { pc = 0x46971c; continue; }
  pc = 0x4696ce; continue;
 }
 0x4696ce => {
  { let v: u32 = 0x8u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4696d5; continue;
 }
 0x4696d5 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4696db); f_0046cc87(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x46973d; continue; }
  pc = 0x4696e0; continue;
 }
 0x4696e0 => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x8u32); }
  if !cpu.zf { pc = 0x4696eb; continue; }
  pc = 0x4696e6; continue;
 }
 0x4696e6 => {
  { cpu.sub32(cpu.ebx, 0x37u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x46973d; continue; }
  pc = 0x4696eb; continue;
 }
 0x4696eb => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4696ee; continue;
 }
 0x4696ee => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = v; }
  cpu.push(0x469702); f_004694ef(cpu);
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.sub32(cpu.edi, 0xfu32); }
  if (cpu.sf != cpu.of) { pc = 0x469687; continue; }
  pc = 0x46970e; continue;
 }
 0x46970e => {
  pc = 0x46973d; continue;
 }
 0x469710 => {
  { let v: u32 = 0x10u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4696ee; continue;
 }
 0x46971c => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x10u32); }
  if !cpu.zf { pc = 0x4696d5; continue; }
  pc = 0x469722; continue;
 }
 0x469722 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x469728); f_0046ccaf(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x46973d; continue; }
  pc = 0x46972d; continue;
 }
 0x46972d => {
  pc = 0x4696eb; continue;
 }
 0x46972f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))) | 0x1u32; cpu.w32(0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  pc = 0x46973d; continue;
 }
 0x46973d => {
  { cpu.sub32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  if !cpu.zf { pc = 0x469786; continue; }
  pc = 0x469744; continue;
 }
 0x469744 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))) | 0x2u32; cpu.w32(0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  pc = 0x469752; continue;
 }
 0x469752 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x469784; continue; }
  pc = 0x469759; continue;
 }
 0x469759 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = v; }
  cpu.push(0x46976e); f_00468e93(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = 0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  if cpu.zf { pc = 0x469781; continue; }
  pc = 0x46977c; continue;
 }
 0x46977c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)) & 0xfffffffeu32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x469752; continue;
 }
 0x469781 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)) | 0x4u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x469784; continue;
 }
 0x469784 => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x469786; continue;
 }
 0x469786 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(1))) & 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  cpu.push(0x469794); f_00468c01(cpu);
  pc = 0x469799; continue;
 }
 0x469796 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  pc = 0x469799; continue;
 }
 0x469799 => {
  { cpu.sub32(cpu.edi, 0x10u32); }
  if !cpu.zf { pc = 0x4697ac; continue; }
  pc = 0x46979e; continue;
 }
 0x46979e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.r32(0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))), 0x2u32); cpu.w32(0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  pc = 0x4697ac; continue;
 }
 0x4697ac => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004697b5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4697b5); }
 let mut pc: u32 = 0x4697b5;
 loop { match pc {
 0x4697b5 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x4697d0); f_00468ce6(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4698e6; continue; }
  pc = 0x4697d8; continue;
 }
 0x4697d8 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = v; }
  cpu.push(0x4697e7); f_00469574(cpu);
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), cpu.edi); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4698c9; continue; }
  pc = 0x4697f2; continue;
 }
 0x4697f2 => {
  { cpu.sub32(cpu.ebx, 0xffffffffu32); }
  if cpu.zf { pc = 0x469871; continue; }
  pc = 0x4697f7; continue;
 }
 0x4697f7 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { cpu.sub32(cpu.edi, cpu.ecx); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  if cpu.zf { pc = 0x469805; continue; }
  pc = 0x469800; continue;
 }
 0x469800 => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), cpu.eax); }
  if !cpu.zf { pc = 0x46980f; continue; }
  pc = 0x469805; continue;
 }
 0x469805 => {
  { cpu.sub32(cpu.ebx, 0x2du32); }
  if cpu.zf { pc = 0x469853; continue; }
  pc = 0x46980a; continue;
 }
 0x46980a => {
  { cpu.sub32(cpu.ebx, 0x2bu32); }
  if cpu.zf { pc = 0x469853; continue; }
  pc = 0x46980f; continue;
 }
 0x46980f => {
  { cpu.sub32(cpu.ebx, 0x2eu32); }
  if !cpu.zf { pc = 0x469823; continue; }
  pc = 0x469814; continue;
 }
 0x469814 => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), cpu.ecx); }
  if !cpu.zf { pc = 0x46983a; continue; }
  pc = 0x469819; continue;
 }
 0x469819 => {
  { cpu.sub32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)), cpu.ecx); }
  if !cpu.zf { pc = 0x46983a; continue; }
  pc = 0x46981e; continue;
 }
 0x46981e => {
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x469853; continue;
 }
 0x469823 => {
  { cpu.sub32(cpu.ebx, 0x45u32); }
  if cpu.zf { pc = 0x46982d; continue; }
  pc = 0x469828; continue;
 }
 0x469828 => {
  { cpu.sub32(cpu.ebx, 0x65u32); }
  if !cpu.zf { pc = 0x46983a; continue; }
  pc = 0x46982d; continue;
 }
 0x46982d => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), cpu.ecx); }
  if !cpu.zf { pc = 0x46983a; continue; }
  pc = 0x469832; continue;
 }
 0x469832 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x469853; continue;
 }
 0x46983a => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x469840); f_0046cc87(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x46987f; continue; }
  pc = 0x469845; continue;
 }
 0x469845 => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x469850; continue; }
  pc = 0x46984b; continue;
 }
 0x46984b => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x469853; continue;
 }
 0x469850 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x469853; continue;
 }
 0x469853 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = v; }
  cpu.push(0x469867); f_004694ef(cpu);
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0xcu32.wrapping_add(cpu.ebp))); }
  if (cpu.sf != cpu.of) { pc = 0x4697f2; continue; }
  pc = 0x46986f; continue;
 }
 0x46986f => {
  pc = 0x46987f; continue;
 }
 0x469871 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))) | 0x1u32; cpu.w32(0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  pc = 0x46987f; continue;
 }
 0x46987f => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x1u32); }
  if !cpu.zf { pc = 0x4698be; continue; }
  pc = 0x469885; continue;
 }
 0x469885 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = v; }
  cpu.push(0x46989a); f_00468e93(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x4698b0; continue; }
  pc = 0x46989f; continue;
 }
 0x46989f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))) & 0xfffffffeu32; cpu.w32(0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  pc = 0x4698be; continue;
 }
 0x4698b0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))) | 0x2u32; cpu.w32(0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  pc = 0x4698be; continue;
 }
 0x4698be => {
  { cpu.sub32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x4698c9; continue; }
  pc = 0x4698c4; continue;
 }
 0x4698c4 => {
  { cpu.sub32(cpu.edi, cpu.r32(0xcu32.wrapping_add(cpu.ebp))); }
  if !cpu.zf { pc = 0x4698d7; continue; }
  pc = 0x4698c9; continue;
 }
 0x4698c9 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))) | 0x2u32; cpu.w32(0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  pc = 0x4698d7; continue;
 }
 0x4698d7 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u8 = cpu.and8(cpu.r8(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(1))), 0x0u8); cpu.w8(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  cpu.push(0x4698e5); f_00468c01(cpu);
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x4698e6; continue;
 }
 0x4698e6 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004698ee(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4698ee); }
 let mut pc: u32 = 0x4698ee;
 loop { match pc {
 0x4698ee => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)) | 0xffffffffu32; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.or32(cpu.r32(0x30u32.wrapping_add(cpu.esi)), 0xffffffffu32); cpu.w32(0x30u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x2cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x34u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = 0x47bc98u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x469928); f_00468b14(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046992d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46992d); }
 let mut pc: u32 = 0x46992d;
 loop { match pc {
 0x46992d => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x469935); f_00469949(cpu);
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.esp)), 0x1u8); }
  if cpu.zf { pc = 0x469943; continue; }
  pc = 0x46993c; continue;
 }
 0x46993c => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x469942); f_0046a161(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x469943; continue;
 }
 0x469943 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469949(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469949); }
 let mut pc: u32 = 0x469949;
 loop { match pc {
 0x469949 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = 0x34u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = 0x47bc98u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46995b); f_00468b1f(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x469963); f_00469a9a(cpu);
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.esi)), 0x0u32); }
  if cpu.zf { pc = 0x469977; continue; }
  pc = 0x469969; continue;
 }
 0x469969 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x469977; continue; }
  pc = 0x469970; continue;
 }
 0x469970 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x469976); f_0046a161(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x469977; continue;
 }
 0x469977 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469979(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469979); }
 let mut pc: u32 = 0x469979;
 loop { match pc {
 0x469979 => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.eax)), 0x0u32); }
  if !cpu.zf { pc = 0x4699a8; continue; }
  pc = 0x469981; continue;
 }
 0x469981 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x46999f; continue; }
  pc = 0x469989; continue;
 }
 0x469989 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x46999f; continue; }
  pc = 0x469991; continue;
 }
 0x469991 => {
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.edx); cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.r32(0x8u32.wrapping_add(cpu.eax)), 0x0u32); cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.eax), v); }
  pc = 0x4699aa; continue;
 }
 0x46999f => {
  { let v: u32 = 0x1u32; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  pc = 0x4699aa; continue;
 }
 0x4699a8 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x4699aa; continue;
 }
 0x4699aa => {
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004699ad(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4699ad); }
 let mut pc: u32 = 0x4699ad;
 loop { match pc {
 0x4699ad => {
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
  if cpu.zf { pc = 0x4699f9; continue; }
  pc = 0x4699c4; continue;
 }
 0x4699c4 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  pc = 0x4699c7; continue;
 }
 0x4699c7 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esi)), 0x0u32); }
  if !cpu.zf { pc = 0x4699de; continue; }
  pc = 0x4699cd; continue;
 }
 0x4699cd => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x20u32.wrapping_add(cpu.esi))); }
  if !cpu.cf { pc = 0x4699de; continue; }
  pc = 0x4699d5; continue;
 }
 0x4699d5 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0x1cu32.wrapping_add(cpu.esi))); cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  pc = 0x4699ee; continue;
 }
 0x4699de => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.edi)) as u32; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x1cu32.wrapping_add(cpu.eax)); cpu.push(0x4699e9); cpu.call(t);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x4699f9; continue; }
  pc = 0x4699ee; continue;
 }
 0x4699ee => {
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4699c7; continue; }
  pc = 0x4699f9; continue;
 }
 0x4699f9 => {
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
pub fn f_00469a03(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469a03); }
 let mut pc: u32 = 0x469a03;
 loop { match pc {
 0x469a03 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esi)), 0x0u32); }
  if cpu.zf { pc = 0x469a5b; continue; }
  pc = 0x469a16; continue;
 }
 0x469a16 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.esi)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x469a24; continue; }
  pc = 0x469a1c; continue;
 }
 0x469a1c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  let t = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.push(0x469a21); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x469a24; continue;
 }
 0x469a24 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x469a51; continue; }
  pc = 0x469a2e; continue;
 }
 0x469a2e => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  pc = 0x469a31; continue;
 }
 0x469a31 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.esi)), 0xffffffffu32); }
  if cpu.zf { pc = 0x469a51; continue; }
  pc = 0x469a37; continue;
 }
 0x469a37 => {
  { let v: u8 = cpu.r8(0xcu32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  let t = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.push(0x469a47); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x469a31; continue; }
  pc = 0x469a51; continue;
 }
 0x469a51 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 0x469a5b => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  pc = 0x469a5e; continue;
 }
 0x469a5e => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x469a51; continue; }
  pc = 0x469a62; continue;
 }
 0x469a62 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.push(0x469a69); cpu.call(t);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x469a51; continue; }
  pc = 0x469a6e; continue;
 }
 0x469a6e => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if (cpu.sf != cpu.of) { pc = 0x469a7c; continue; }
  pc = 0x469a7a; continue;
 }
 0x469a7a => {
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  pc = 0x469a7c; continue;
 }
 0x469a7c => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x469a5e; continue; }
  pc = 0x469a80; continue;
 }
 0x469a80 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469a8a); f_0046d8b0(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)).wrapping_add(cpu.edi); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)).wrapping_add(cpu.edi); cpu.w32(0x28u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)).wrapping_add(cpu.edi); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ebx.wrapping_sub(cpu.edi); cpu.ebx = v; }
  pc = 0x469a5e; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469a9a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469a9a); }
 let mut pc: u32 = 0x469a9a;
 loop { match pc {
 0x469a9a => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x2cu32.wrapping_add(cpu.ecx))); }
  if cpu.cf { pc = 0x469aad; continue; }
  pc = 0x469aa2; continue;
 }
 0x469aa2 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x18u32.wrapping_add(cpu.ecx))); }
  if (!cpu.cf && !cpu.zf) { pc = 0x469aad; continue; }
  pc = 0x469aaa; continue;
 }
 0x469aaa => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x469aad => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469ab1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469ab1); }
 let mut pc: u32 = 0x469ab1;
 loop { match pc {
 0x469ab1 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ecx)), 0x0u32); }
  if !cpu.zf { pc = 0x469acc; continue; }
  pc = 0x469ab7; continue;
 }
 0x469ab7 => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ecx)), 0x0u32); }
  if !cpu.zf { pc = 0x469acc; continue; }
  pc = 0x469abd; continue;
 }
 0x469abd => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  let t = cpu.r32(0x28u32.wrapping_add(cpu.eax)); cpu.push(0x469ac2); cpu.call(t);
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, 0x2u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x469acc => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469acf(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469acf); }
 let mut pc: u32 = 0x469acf;
 loop { match pc {
 0x469acf => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = 0x200u32; cpu.push(v); }
  cpu.push(0x469adc); f_0046a2f0(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x469ae6; continue; }
  pc = 0x469ae1; continue;
 }
 0x469ae1 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x469ae6 => {
  { let v: u32 = 0x200u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x469af7); f_00469afc(cpu);
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469afc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469afc); }
 let mut pc: u32 = 0x469afc;
 loop { match pc {
 0x469afc => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.esi)), 0x0u32); }
  if cpu.zf { pc = 0x469b13; continue; }
  pc = 0x469b05; continue;
 }
 0x469b05 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x469b13; continue; }
  pc = 0x469b0c; continue;
 }
 0x469b0c => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x469b12); f_0046a161(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x469b13; continue;
 }
 0x469b13 => {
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
pub fn f_00469b2c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469b2c); }
 let mut pc: u32 = 0x469b2c;
 loop { match pc {
 0x469b2c => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469b32(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469b32); }
 let mut pc: u32 = 0x469b32;
 loop { match pc {
 0x469b32 => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  let t = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.push(0x469b41); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469b44(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469b44); }
 let mut pc: u32 = 0x469b44;
 loop { match pc {
 0x469b44 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x28u32.wrapping_add(cpu.esi))); }
  if !cpu.cf { pc = 0x469b5a; continue; }
  pc = 0x469b4f; continue;
 }
 0x469b4f => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x469b58); f_00468e93(cpu);
  pc = 0x469b9c; continue;
 }
 0x469b5a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.push(0x469b67); cpu.call(t);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x469b70; continue; }
  pc = 0x469b6c; continue;
 }
 0x469b6c => {
  { let v: u32 = cpu.or32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x469b9c; continue;
 }
 0x469b70 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esi)), 0x0u32); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  if !cpu.zf { pc = 0x469b99; continue; }
  pc = 0x469b7b; continue;
 }
 0x469b7b => {
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x469b99; continue; }
  pc = 0x469b82; continue;
 }
 0x469b82 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x469b91); f_0046b170(cpu);
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x469b99; continue;
 }
 0x469b99 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x469b9c; continue;
 }
 0x469b9c => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469ba0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469ba0); }
 let mut pc: u32 = 0x469ba0;
 loop { match pc {
 0x469ba0 => {
  cpu.push(0x469ba5); f_00469bb8(cpu);
  cpu.push(0x469baa); f_0046dc35(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x48a620u32, v); }
  cpu.push(0x469bb4); f_0046dbe5(cpu);
  {  }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469bb7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469bb7); }
 let mut pc: u32 = 0x469bb7;
 loop { match pc {
 0x469bb7 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469bb8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469bb8); }
 let mut pc: u32 = 0x469bb8;
 loop { match pc {
 0x469bb8 => {
  { let v: u32 = 0x46e00eu32; cpu.eax = v; }
  { let v: u32 = 0x46dcb8u32; cpu.w32(0x4826d4u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4826d0u32, v); }
  { let v: u32 = 0x46dd1eu32; cpu.w32(0x4826d8u32, v); }
  { let v: u32 = 0x46dc5eu32; cpu.w32(0x4826dcu32, v); }
  { let v: u32 = 0x46dd06u32; cpu.w32(0x4826e0u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4826e4u32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469bf0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469bf0); }
 let mut pc: u32 = 0x469bf0;
 loop { match pc {
 0x469bf0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x47bcc8u32; cpu.push(v); }
  { let v = 0x46c83cu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.imul2_32(cpu.eax, cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)).wrapping_add(cpu.eax); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x469c27; continue;
 }
 0x469c27 => {
  { let v: u32 = cpu.dec32(cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  if cpu.sf { pc = 0x469c37; continue; }
  pc = 0x469c2c; continue;
 }
 0x469c2c => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)).wrapping_sub(cpu.esi); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  let t = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(0x469c35); cpu.call(t);
  pc = 0x469c27; continue;
 }
 0x469c37 => {
  { let v: u32 = 0x1u32; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.or32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0xffffffffu32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x469c47); f_00469c58(cpu);
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469c58(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469c58); }
 let mut pc: u32 = 0x469c58;
 loop { match pc {
 0x469c58 => {
  { cpu.sub32(cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x469c6f; continue; }
  pc = 0x469c5e; continue;
 }
 0x469c5e => {
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469c6f); f_00469c70(cpu);
  pc = 0x469c6f; continue;
 }
 0x469c6f => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469c70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469c70); }
 let mut pc: u32 = 0x469c70;
 loop { match pc {
 0x469c70 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x47bcd8u32; cpu.push(v); }
  { let v = 0x46c83cu32; cpu.push(v); }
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
  pc = 0x469c99; continue;
 }
 0x469c99 => {
  { let v: u32 = cpu.dec32(cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  if cpu.sf { pc = 0x469cb9; continue; }
  pc = 0x469c9e; continue;
 }
 0x469c9e => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  let t = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(0x469caa); cpu.call(t);
  pc = 0x469c99; continue;
 }
 0x469cb9 => {
  { let v: u32 = cpu.or32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0xffffffffu32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469cac(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469cac); }
 let mut pc: u32 = 0x469cac;
 loop { match pc {
 0x469cac => {
  { let v = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469cb4); f_0046e52e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469cb6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469cb6); }
 let mut pc: u32 = 0x469cb6;
 loop { match pc {
 0x469cb6 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.esp = v; }
  { let v: u32 = cpu.or32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0xffffffffu32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469cce(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469cce); }
 let mut pc: u32 = 0x469cce;
 loop { match pc {
 0x469cce => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0xcu32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ebp = v; }
  pc = cpu.eax; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469d02(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469d02); }
 let mut pc: u32 = 0x469d02;
 loop { match pc {
 0x469d02 => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let a = cpu.r32(0x0u32.wrapping_add(cpu.esp)); let b = cpu.eax; { let v: u32 = b; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); } { let v: u32 = a; cpu.eax = v; } }
  pc = cpu.eax; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469d09(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469d09); }
 let mut pc: u32 = 0x469d09;
 loop { match pc {
 0x469d09 => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let a = cpu.r32(0x0u32.wrapping_add(cpu.esp)); let b = cpu.eax; { let v: u32 = b; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); } { let v: u32 = a; cpu.eax = v; } }
  pc = cpu.eax; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469d10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469d10); }
 let mut pc: u32 = 0x469d10;
 loop { match pc {
 0x469d10 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x469d38u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469d38); f_00477040(cpu);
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
pub fn f_00469d95(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469d95); }
 let mut pc: u32 = 0x469d95;
 loop { match pc {
 0x469d95 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)), 0x0u32); cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x469de9u32; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469dda); f_0046e960(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469de9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469de9); }
 let mut pc: u32 = 0x469de9;
 loop { match pc {
 0x469de9 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { cpu.df = false; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469e09); f_0046e13b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469e0e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469e0e); }
 let mut pc: u32 = 0x469e0e;
 loop { match pc {
 0x469e0e => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x34u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x469ec4u32; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x469e96u32; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esp; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xffffffd8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = 0x1u32; cpu.w32(0xffffffccu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffd0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xffffffd0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(v); }
  cpu.push(0x469e8d); f_0046ea13(cpu);
  let t = cpu.r32(0x68u32.wrapping_add(cpu.eax)); cpu.push(0x469e90); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xffffffccu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x469eb3; continue; }
  pc = 0x469e9c; continue;
 }
 0x469e9c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  pc = 0x469ebc; continue;
 }
 0x469eb3 => {
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  pc = 0x469ebc; continue;
 }
 0x469ebc => {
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
pub fn f_00469ec4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469ec4); }
 let mut pc: u32 = 0x469ec4;
 loop { match pc {
 0x469ec4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x66u32; cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x469ee7; continue; }
  pc = 0x469ed8; continue;
 }
 0x469ed8 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x24u32.wrapping_add(cpu.eax), v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x469f34; continue;
 }
 0x469ee7 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.eax)); cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469f0e); f_0046e13b(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x24u32.wrapping_add(cpu.eax)), 0x0u32); }
  if !cpu.zf { pc = 0x469f25; continue; }
  pc = 0x469f1a; continue;
 }
 0x469f1a => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469f25); f_00469d10(cpu);
  pc = 0x469f25; continue;
 }
 0x469f25 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebx)); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.ebp = v; }
  pc = cpu.r32(0x18u32.wrapping_add(cpu.ebx)); continue;
 }
 0x469f34 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469f39(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469f39); }
 let mut pc: u32 = 0x469f39;
 loop { match pc {
 0x469f39 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.edi)); cpu.ebx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  if (cpu.sf != cpu.of) { pc = 0x469f90; continue; }
  pc = 0x469f57; continue;
 }
 0x469f57 => {
  { cpu.sub32(cpu.esi, 0xffffffffu32); }
  if !cpu.zf { pc = 0x469f61; continue; }
  pc = 0x469f5c; continue;
 }
 0x469f5c => {
  cpu.push(0x469f61); f_0046e0e5(cpu);
  pc = 0x469f61; continue;
 }
 0x469f61 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(4))), cpu.ecx); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  if (cpu.sf == cpu.of) { pc = 0x469f76; continue; }
  pc = 0x469f71; continue;
 }
 0x469f71 => {
  { cpu.sub32(cpu.ecx, cpu.r32(0x8u32.wrapping_add(cpu.eax))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x469f7b; continue; }
  pc = 0x469f76; continue;
 }
 0x469f76 => {
  { cpu.sub32(cpu.esi, 0xffffffffu32); }
  if !cpu.zf { pc = 0x469f87; continue; }
  pc = 0x469f7b; continue;
 }
 0x469f7b => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x469f87; continue;
 }
 0x469f87 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if (cpu.sf == cpu.of) { pc = 0x469f57; continue; }
  pc = 0x469f8d; continue;
 }
 0x469f8d => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x469f90; continue;
 }
 0x469f90 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { cpu.sub32(cpu.eax, cpu.r32(0xcu32.wrapping_add(cpu.edi))); }
  if (!cpu.cf && !cpu.zf) { pc = 0x469fa4; continue; }
  pc = 0x469fa0; continue;
 }
 0x469fa0 => {
  { cpu.sub32(cpu.esi, cpu.eax); }
  if (cpu.cf || cpu.zf) { pc = 0x469fa9; continue; }
  pc = 0x469fa4; continue;
 }
 0x469fa4 => {
  cpu.push(0x469fa9); f_0046e0e5(cpu);
  pc = 0x469fa9; continue;
 }
 0x469fa9 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469fb4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469fb4); }
 let mut pc: u32 = 0x469fb4;
 loop { match pc {
 0x469fb4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x469fccu32; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469fcc); f_00477040(cpu);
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
pub fn f_00469fd4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469fd4); }
 let mut pc: u32 = 0x469fd4;
 loop { match pc {
 0x469fd4 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.r32(0x4u32.wrapping_add(cpu.ecx)), 0x6u32); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  if cpu.zf { pc = 0x469ff5; continue; }
  pc = 0x469fe6; continue;
 }
 0x469fe6 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x3u32; cpu.eax = v; }
  pc = 0x469ff5; continue;
 }
 0x469ff5 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469ff6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469ff6); }
 let mut pc: u32 = 0x469ff6;
 loop { match pc {
 0x469ff6 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0xfffffffeu32; cpu.push(v); }
  { let v = 0x469fd4u32; cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  pc = 0x46a013; continue;
 }
 0x46a013 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0xffffffffu32); }
  if cpu.zf { pc = 0x46a050; continue; }
  pc = 0x46a022; continue;
 }
 0x46a022 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x24u32.wrapping_add(cpu.esp))); }
  if cpu.zf { pc = 0x46a050; continue; }
  pc = 0x46a028; continue;
 }
 0x46a028 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(2)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.ebx).wrapping_add(cpu.esi.wrapping_mul(4))), 0x0u32); }
  if !cpu.zf { pc = 0x46a04e; continue; }
  pc = 0x46a03c; continue;
 }
 0x46a03c => {
  { let v = 0x101u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.eax = v; }
  cpu.push(0x46a04a); f_0046a08a(cpu);
  let t = cpu.r32(0x8u32.wrapping_add(cpu.ebx).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.push(0x46a04e); cpu.call(t);
  pc = 0x46a04e; continue;
 }
 0x46a04e => {
  pc = 0x46a013; continue;
 }
 0x46a050 => {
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
pub fn f_0046a05e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46a05e); }
 let mut pc: u32 = 0x46a05e;
 loop { match pc {
 0x46a05e => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.ecx)), 0x469fd4u32); }
  if !cpu.zf { pc = 0x46a080; continue; }
  pc = 0x46a070; continue;
 }
 0x46a070 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ecx)), cpu.edx); }
  if !cpu.zf { pc = 0x46a080; continue; }
  pc = 0x46a07b; continue;
 }
 0x46a07b => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x46a080; continue;
 }
 0x46a080 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046a081(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46a081); }
 let mut pc: u32 = 0x46a081;
 loop { match pc {
 0x46a081 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x4821e4u32; cpu.ebx = v; }
  pc = 0x46a094; continue;
 }
 0x46a094 => {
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
pub fn f_0046a08a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46a08a); }
 let mut pc: u32 = 0x46a08a;
 loop { match pc {
 0x46a08a => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x4821e4u32; cpu.ebx = v; }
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
pub fn f_0046a0a2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46a0a2); }
 let mut pc: u32 = 0x46a0a2;
 loop { match pc {
 0x46a0a2 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x46a0a8); f_0046ca08(cpu);
  { let v = cpu.r32(0x48bf50u32); cpu.push(v); }
  cpu.push(0x46a0b3); f_0046eb1a(cpu);
  { let v: u32 = cpu.r32(0x48bf50u32); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x48bf4cu32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.edx); cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if !cpu.cf { pc = 0x46a108; continue; }
  pc = 0x46a0cb; continue;
 }
 0x46a0cb => {
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x46a0d1); f_0046eb1a(cpu);
  { let v: u32 = cpu.eax.wrapping_add(0x10u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x48bf50u32); cpu.push(v); }
  cpu.push(0x46a0e0); f_0046c0e3(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x46a0eb; continue; }
  pc = 0x46a0e7; continue;
 }
 0x46a0e7 => {
  { let v: u32 = cpu.xor32(cpu.esi, cpu.esi); cpu.esi = v; }
  pc = 0x46a117; continue;
 }
 0x46a0eb => {
  { let v: u32 = cpu.r32(0x48bf4cu32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.r32(0x48bf50u32)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x48bf50u32, v); }
  { let v: u32 = cpu.sar32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x48bf4cu32, v); }
  pc = 0x46a108; continue;
 }
 0x46a108 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.add32(cpu.r32(0x48bf4cu32), 0x4u32); cpu.w32(0x48bf4cu32, v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x46a117; continue;
 }
 0x46a117 => {
  cpu.push(0x46a11c); f_0046ca11(cpu);
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046a120(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46a120); }
 let mut pc: u32 = 0x46a120;
 loop { match pc {
 0x46a120 => {
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x46a129); f_0046a0a2(cpu);
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046a132(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46a132); }
 let mut pc: u32 = 0x46a132;
 loop { match pc {
 0x46a132 => {
  { let v = 0x80u32; cpu.push(v); }
  cpu.push(0x46a13c); f_0046c00f(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x48bf50u32, v); }
  if !cpu.zf { pc = 0x46a153; continue; }
  pc = 0x46a146; continue;
 }
 0x46a146 => {
  { let v = 0x18u32; cpu.push(v); }
  cpu.push(0x46a14d); f_0046c568(cpu);
  { let v: u32 = cpu.r32(0x48bf50u32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x46a153; continue;
 }
 0x46a153 => {
  { let v: u32 = cpu.and32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x0u32); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x48bf50u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x48bf4cu32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046a161(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46a161); }
 let mut pc: u32 = 0x46a161;
 loop { match pc {
 0x46a161 => {
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x46a16a); f_0046c09b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046a170(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46a170); }
 let mut pc: u32 = 0x46a170;
 loop { match pc {
 0x46a170 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x46a1f3; continue; }
  pc = 0x46a179; continue;
 }
 0x46a179 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.and32(cpu.esi, 0x3u32); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  if !cpu.zf { pc = 0x46a194; continue; }
  pc = 0x46a18d; continue;
 }
 0x46a18d => {
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  if !cpu.zf { pc = 0x46a201; continue; }
  pc = 0x46a192; continue;
 }
 0x46a192 => {
  pc = 0x46a1b5; continue;
 }
 0x46a194 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if cpu.zf { pc = 0x46a1c2; continue; }
  pc = 0x46a19d; continue;
 }
 0x46a19d => {
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x46a1ca; continue; }
  pc = 0x46a1a1; continue;
 }
 0x46a1a1 => {
  { cpu.and32(cpu.esi, 0x3u32); }
  if !cpu.zf { pc = 0x46a194; continue; }
  pc = 0x46a1a9; continue;
 }
 0x46a1a9 => {
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  if !cpu.zf { pc = 0x46a201; continue; }
  pc = 0x46a1b0; continue;
 }
 0x46a1b0 => {
  { let v: u32 = cpu.and32(cpu.ebx, 0x3u32); cpu.ebx = v; }
  if cpu.zf { pc = 0x46a1c2; continue; }
  pc = 0x46a1b5; continue;
 }
 0x46a1b5 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x46a1ee; continue; }
  pc = 0x46a1bf; continue;
 }
 0x46a1bf => {
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  if !cpu.zf { pc = 0x46a1b5; continue; }
  pc = 0x46a1c2; continue;
 }
 0x46a1c2 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46a1ca => {
  { cpu.and32(cpu.edi, 0x3u32); }
  if cpu.zf { pc = 0x46a1e4; continue; }
  pc = 0x46a1d2; continue;
 }
 0x46a1d2 => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if cpu.zf { pc = 0x46a266; continue; }
  pc = 0x46a1dc; continue;
 }
 0x46a1dc => {
  { cpu.and32(cpu.edi, 0x3u32); }
  if !cpu.zf { pc = 0x46a1d2; continue; }
  pc = 0x46a1e4; continue;
 }
 0x46a1e4 => {
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  if !cpu.zf { pc = 0x46a257; continue; }
  pc = 0x46a1eb; continue;
 }
 0x46a1eb => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x46a1ee; continue;
 }
 0x46a1ee => {
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  if !cpu.zf { pc = 0x46a1eb; continue; }
  pc = 0x46a1f1; continue;
 }
 0x46a1f1 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x46a1f3; continue;
 }
 0x46a1f3 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46a1f9 => {
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if cpu.zf { pc = 0x46a1b0; continue; }
  pc = 0x46a201; continue;
 }
 0x46a201 => {
  { let v: u32 = 0x7efefeffu32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax ^ cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { cpu.and32(cpu.eax, 0x81010100u32); }
  if cpu.zf { pc = 0x46a1f9; continue; }
  pc = 0x46a21b; continue;
 }
 0x46a21b => {
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x46a24b; continue; }
  pc = 0x46a21f; continue;
 }
 0x46a21f => {
  { cpu.and8(((cpu.edx >> 8) as u8), ((cpu.edx >> 8) as u8)); }
  if cpu.zf { pc = 0x46a241; continue; }
  pc = 0x46a223; continue;
 }
 0x46a223 => {
  { cpu.and32(cpu.edx, 0xff0000u32); }
  if cpu.zf { pc = 0x46a237; continue; }
  pc = 0x46a22b; continue;
 }
 0x46a22b => {
  { cpu.and32(cpu.edx, 0xff000000u32); }
  if !cpu.zf { pc = 0x46a1f9; continue; }
  pc = 0x46a233; continue;
 }
 0x46a233 => {
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x46a24f; continue;
 }
 0x46a237 => {
  { let v: u32 = cpu.edx & 0xffffu32; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x46a24f; continue;
 }
 0x46a241 => {
  { let v: u32 = cpu.edx & 0xffu32; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x46a24f; continue;
 }
 0x46a24b => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x46a24f; continue;
 }
 0x46a24f => {
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if cpu.zf { pc = 0x46a261; continue; }
  pc = 0x46a257; continue;
 }
 0x46a257 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x46a259; continue;
 }
 0x46a259 => {
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { pc = 0x46a259; continue; }
  pc = 0x46a261; continue;
 }
 0x46a261 => {
  { let v: u32 = cpu.and32(cpu.ebx, 0x3u32); cpu.ebx = v; }
  if !cpu.zf { pc = 0x46a1eb; continue; }
  pc = 0x46a266; continue;
 }
 0x46a266 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046a26e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46a26e); }
 let mut pc: u32 = 0x46a26e;
 loop { match pc {
 0x46a26e => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x47bce8u32; cpu.push(v); }
  { let v = 0x46c83cu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x46a29c; continue;
 }
 0x46a29c => {
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x10u32.wrapping_add(cpu.ebp))); }
  if (cpu.sf == cpu.of) { pc = 0x46a2b7; continue; }
  pc = 0x46a2a4; continue;
 }
 0x46a2a4 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(0x46a2ac); cpu.call(t);
  { let v: u32 = cpu.esi.wrapping_add(cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x46a29c; continue;
 }
 0x46a2b7 => {
  { let v: u32 = 0x1u32; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.or32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0xffffffffu32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x46a2c7); f_0046a2d8(cpu);
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(24);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046a2d8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46a2d8); }
 let mut pc: u32 = 0x46a2d8;
 loop { match pc {
 0x46a2d8 => {
  { cpu.sub32(cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x46a2ef; continue; }
  pc = 0x46a2de; continue;
 }
 0x46a2de => {
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x46a2ef); f_00469c70(cpu);
  pc = 0x46a2ef; continue;
 }
 0x46a2ef => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046a2f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46a2f0); }
 let mut pc: u32 = 0x46a2f0;
 loop { match pc {
 0x46a2f0 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x46a2fb); f_0046c021(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046a300(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46a300); }
 let mut pc: u32 = 0x46a300;
 loop { match pc {
 0x46a300 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = 0x48a6d8u32; cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.eax)), 0x0u32); }
  if !cpu.zf { pc = 0x46a353; continue; }
  pc = 0x46a318; continue;
 }
 0x46a318 => {
  { let v: u8 = 0xffu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edi; cpu.edi = v; }
  pc = 0x46a31c; continue;
 }
 0x46a31c => {
  { let v: u8 = cpu.or8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x46a34e; continue; }
  pc = 0x46a320; continue;
 }
 0x46a320 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub8(((cpu.eax >> 8) as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x46a31c; continue; }
  pc = 0x46a32a; continue;
 }
 0x46a32a => {
  { let v: u8 = (cpu.eax as u8).wrapping_sub(0x41u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0x1au8); }
  { let v: u8 = cpu.sbb8((cpu.ecx as u8), (cpu.ecx as u8)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8) & 0x20u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add((cpu.ecx as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x41u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let a = (cpu.eax as u8); let b = ((cpu.eax >> 8) as u8); { let v: u8 = b; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; } { let v: u8 = a; cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); } }
  { let v: u8 = (cpu.eax as u8).wrapping_sub(0x41u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0x1au8); }
  { let v: u8 = cpu.sbb8((cpu.ecx as u8), (cpu.ecx as u8)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8) & 0x20u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add((cpu.ecx as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x41u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), ((cpu.eax >> 8) as u8)); }
  if cpu.zf { pc = 0x46a31c; continue; }
  pc = 0x46a34a; continue;
 }
 0x46a34a => {
  { let v: u8 = cpu.sbb8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.sbb8((cpu.eax as u8), 0xffu8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x46a34e; continue;
 }
 0x46a34e => {
  { let v: u32 = (cpu.eax as u8) as i8 as i32 as u32; cpu.eax = v; }
  pc = 0x46a3cb; continue;
 }
 0x46a353 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x48ae08u32)); cpu.w32(0x48ae08u32, v); }
  { cpu.sub32(cpu.r32(0x48ae04u32), 0x0u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x46a367; continue; }
  pc = 0x46a363; continue;
 }
 0x46a363 => {
  { let v = 0x0u32; cpu.push(v); }
  pc = 0x46a37c; continue;
 }
 0x46a367 => {
  { let v: u32 = cpu.dec32(cpu.r32(0x48ae08u32)); cpu.w32(0x48ae08u32, v); }
  { let v = 0x13u32; cpu.push(v); }
  cpu.push(0x46a375); f_0046eb88(cpu);
  { let v: u32 = 0x1u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  pc = 0x46a37c; continue;
 }
 0x46a37c => {
  { let v: u32 = 0xffu32; cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  {  }
  pc = 0x46a384; continue;
 }
 0x46a384 => {
  { let v: u8 = cpu.or8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x46a3af; continue; }
  pc = 0x46a388; continue;
 }
 0x46a388 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub8((cpu.eax as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x46a384; continue; }
  pc = 0x46a392; continue;
 }
 0x46a392 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x46a399); f_0046ec6d(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  cpu.push(0x46a3a3); f_0046ec6d(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub8((cpu.ebx as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x46a384; continue; }
  pc = 0x46a3aa; continue;
 }
 0x46a3aa => {
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x46a3af; continue;
 }
 0x46a3af => {
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x46a3bf; continue; }
  pc = 0x46a3b6; continue;
 }
 0x46a3b6 => {
  { let v: u32 = cpu.dec32(cpu.r32(0x48ae08u32)); cpu.w32(0x48ae08u32, v); }
  pc = 0x46a3c9; continue;
 }
 0x46a3bf => {
  { let v = 0x13u32; cpu.push(v); }
  cpu.push(0x46a3c6); f_0046ebe9(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x46a3c9; continue;
 }
 0x46a3c9 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  pc = 0x46a3cb; continue;
 }
 0x46a3cb => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046a3d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46a3d0); }
 let mut pc: u32 = 0x46a3d0;
 loop { match pc {
 0x46a3d0 => {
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
  pc = 0x46a3e4; continue;
 }
 0x46a3e4 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.or8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x46a3f1; continue; }
  pc = 0x46a3ea; continue;
 }
 0x46a3ea => {
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let index = cpu.eax; let at = (0x0u32.wrapping_add(cpu.esp)).wrapping_add((((index as i32) >> 5) as u32).wrapping_mul(4)); let bit = index & 31; let a = cpu.r32(at); cpu.cf = (a >> bit) & 1 != 0; cpu.w32(at, a | (1 << bit)); }
  pc = 0x46a3e4; continue;
 }
 0x46a3f1 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  {  }
  pc = 0x46a3f8; continue;
 }
 0x46a3f8 => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.or8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x46a406; continue; }
  pc = 0x46a3ff; continue;
 }
 0x46a3ff => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let index = cpu.eax; let at = (0x0u32.wrapping_add(cpu.esp)).wrapping_add((((index as i32) >> 5) as u32).wrapping_mul(4)); let bit = index & 31; let a = cpu.r32(at); cpu.cf = (a >> bit) & 1 != 0;  }
  if !cpu.cf { pc = 0x46a3f8; continue; }
  pc = 0x46a406; continue;
 }
 0x46a406 => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046a40e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46a40e); }
 let mut pc: u32 = 0x46a40e;
 loop { match pc {
 0x46a40e => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x46a414); f_0046a48a(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x482200u32; cpu.eax = v; }
  pc = 0x46a421; continue;
 }
 0x46a421 => {
  { cpu.sub32(cpu.ecx, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x46a447; continue; }
  pc = 0x46a425; continue;
 }
 0x46a425 => {
  { let v: u32 = cpu.eax.wrapping_add(0x8u32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.eax, 0x482368u32); }
  if (cpu.sf != cpu.of) { pc = 0x46a421; continue; }
  pc = 0x46a430; continue;
 }
 0x46a430 => {
  { cpu.sub32(cpu.ecx, 0x13u32); }
  if cpu.cf { pc = 0x46a457; continue; }
  pc = 0x46a435; continue;
 }
 0x46a435 => {
  { cpu.sub32(cpu.ecx, 0x24u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x46a457; continue; }
  pc = 0x46a43a; continue;
 }
 0x46a43a => {
  cpu.push(0x46a43f); f_0046a481(cpu);
  { let v: u32 = 0xdu32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46a447 => {
  cpu.push(0x46a44c); f_0046a481(cpu);
  { let v: u32 = cpu.r32(0x482204u32.wrapping_add(cpu.esi.wrapping_mul(8))); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46a457 => {
  { cpu.sub32(cpu.ecx, 0xbcu32); }
  if cpu.cf { pc = 0x46a474; continue; }
  pc = 0x46a45f; continue;
 }
 0x46a45f => {
  { cpu.sub32(cpu.ecx, 0xcau32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x46a474; continue; }
  pc = 0x46a467; continue;
 }
 0x46a467 => {
  cpu.push(0x46a46c); f_0046a481(cpu);
  { let v: u32 = 0x8u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46a474 => {
  cpu.push(0x46a479); f_0046a481(cpu);
  { let v: u32 = 0x16u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046a481(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46a481); }
 let mut pc: u32 = 0x46a481;
 loop { match pc {
 0x46a481 => {
  cpu.push(0x46a486); f_0046ea13(cpu);
  { let v: u32 = cpu.add32(cpu.eax, 0x8u32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046a48a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46a48a); }
 let mut pc: u32 = 0x46a48a;
 loop { match pc {
 0x46a48a => {
  cpu.push(0x46a48f); f_0046ea13(cpu);
  { let v: u32 = cpu.add32(cpu.eax, 0xcu32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046a493(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46a493); }
 let mut pc: u32 = 0x46a493;
 loop { match pc {
 0x46a493 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.push(v); }
  let t = cpu.r32(0x479178u32); cpu.push(0x46a49f); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x46a4ab; continue; }
  pc = 0x46a4a3; continue;
 }
 0x46a4a3 => {
  let t = cpu.r32(0x479070u32); cpu.push(0x46a4a9); cpu.call(t);
  pc = 0x46a4ad; continue;
 }
 0x46a4ab => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x46a4ad; continue;
 }
 0x46a4ad => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46a4bc; continue; }
  pc = 0x46a4b1; continue;
 }
 0x46a4b1 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46a4b7); f_0046a40e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46a4bc => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046a4bf(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46a4bf); }
 let mut pc: u32 = 0x46a4bf;
 loop { match pc {
 0x46a4bf => {
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.push(v); }
  let t = cpu.r32(0x479174u32); cpu.push(0x46a4c9); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x46a4d5; continue; }
  pc = 0x46a4cd; continue;
 }
 0x46a4cd => {
  let t = cpu.r32(0x479070u32); cpu.push(0x46a4d3); cpu.call(t);
  pc = 0x46a4d7; continue;
 }
 0x46a4d5 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x46a4d7; continue;
 }
 0x46a4d7 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46a4e6; continue; }
  pc = 0x46a4db; continue;
 }
 0x46a4db => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46a4e1); f_0046a40e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46a4e6 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046a4f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46a4f0); }
 let mut pc: u32 = 0x46a4f0;
 loop { match pc {
 0x46a4f0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.neg32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u8 = cpu.r8(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.df = true; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edi)), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x46a511; continue; }
  pc = 0x46a50d; continue;
 }
 0x46a50d => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x46a513; continue;
 }
 0x46a511 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x46a513; continue;
 }
 0x46a513 => {
  { cpu.df = false; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046a517(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46a517); }
 let mut pc: u32 = 0x46a517;
 loop { match pc {
 0x46a517 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.r32(0x48af20u32)); }
  if !cpu.cf { pc = 0x46a55c; continue; }
  pc = 0x46a524; continue;
 }
 0x46a524 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x48ae20u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.eax = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4))), 0x1u8); }
  if cpu.zf { pc = 0x46a55c; continue; }
  pc = 0x46a53f; continue;
 }
 0x46a53f => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x46a546); f_0046ef98(cpu);
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x46a54c); f_0046a574(cpu);
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  cpu.push(0x46a554); f_0046eff7(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46a55c => {
  cpu.push(0x46a561); f_0046a481(cpu);
  { let v: u32 = 0x9u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x46a56c); f_0046a48a(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)) & 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046a574(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46a574); }
 let mut pc: u32 = 0x46a574;
 loop { match pc {
 0x46a574 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x46a580); f_0046ef56(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x46a5c2; continue; }
  pc = 0x46a586; continue;
 }
 0x46a586 => {
  { cpu.sub32(cpu.esi, 0x1u32); }
  if cpu.zf { pc = 0x46a590; continue; }
  pc = 0x46a58b; continue;
 }
 0x46a58b => {
  { cpu.sub32(cpu.esi, 0x2u32); }
  if !cpu.zf { pc = 0x46a5a6; continue; }
  pc = 0x46a590; continue;
 }
 0x46a590 => {
  { let v = 0x2u32; cpu.push(v); }
  cpu.push(0x46a597); f_0046ef56(cpu);
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  cpu.push(0x46a5a0); f_0046ef56(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x46a5c2; continue; }
  pc = 0x46a5a6; continue;
 }
 0x46a5a6 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x46a5ac); f_0046ef56(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x479064u32); cpu.push(0x46a5b4); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x46a5c2; continue; }
  pc = 0x46a5b8; continue;
 }
 0x46a5b8 => {
  let t = cpu.r32(0x479070u32); cpu.push(0x46a5be); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x46a5c4; continue;
 }
 0x46a5c2 => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x46a5c4; continue;
 }
 0x46a5c4 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x46a5ca); f_0046eed7(cpu);
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.esi & 0x1fu32; cpu.esi = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 5u32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x48ae20u32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4))) & 0x0u8; cpu.w8(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x46a5f2; continue; }
  pc = 0x46a5e6; continue;
 }
 0x46a5e6 => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x46a5ec); f_0046a40e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x46a5f4; continue;
 }
 0x46a5f2 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x46a5f4; continue;
 }
 0x46a5f4 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046a5f7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46a5f7); }
 let mut pc: u32 = 0x46a5f7;
 loop { match pc {
 0x46a5f7 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x50u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.ecx, cpu.r32(0x48af20u32)); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.cf { pc = 0x46a878; continue; }
  pc = 0x46a612; continue;
 }
 0x46a612 => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 5u32); cpu.eax = v; }
  { let v: u32 = 0x48ae20u32.wrapping_add(cpu.eax.wrapping_mul(4)); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.edi, 2u32); cpu.edi = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.edi.wrapping_mul(1))), 0x1u8); }
  if cpu.zf { pc = 0x46a878; continue; }
  pc = 0x46a636; continue;
 }
 0x46a636 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x46a63d); f_0046ef98(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edi.wrapping_mul(1))); cpu.push(v); }
  let t = cpu.r32(0x479160u32); cpu.push(0x46a649); cpu.call(t);
  { let v: u8 = ((cpu.eax >> 8) as u8) & 0x7fu8; cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if cpu.zf { pc = 0x46a6f0; continue; }
  pc = 0x46a655; continue;
 }
 0x46a655 => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if cpu.zf { pc = 0x46a688; continue; }
  pc = 0x46a65a; continue;
 }
 0x46a65a => {
  { cpu.sub32(cpu.eax, 0x3u32); }
  if cpu.zf { pc = 0x46a693; continue; }
  pc = 0x46a65f; continue;
 }
 0x46a65f => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x46a71e; continue; }
  pc = 0x46a667; continue;
 }
 0x46a667 => {
  cpu.push(0x46a66c); f_0046a481(cpu);
  { let v: u32 = 0x9u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x46a672; continue;
 }
 0x46a672 => {
  { let v: u32 = cpu.or32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0xffffffffu32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x46a676; continue;
 }
 0x46a676 => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x46a67e); f_0046eff7(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x46a886; continue;
 }
 0x46a688 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u16 = 0x2000u16; cpu.w16(0x6u32.wrapping_add(cpu.esi), v); }
  pc = 0x46a69c; continue;
 }
 0x46a693 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u16 = 0x1000u16; cpu.w16(0x6u32.wrapping_add(cpu.esi), v); }
  pc = 0x46a69c; continue;
 }
 0x46a69c => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u16 = 0x1u16; cpu.w16(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.sub32(cpu.eax, 0x2u32); }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0xau32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esi), v); }
  if !cpu.zf { pc = 0x46a6cb; continue; }
  pc = 0x46a6c6; continue;
 }
 0x46a6c6 => {
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esi), v); }
  pc = 0x46a676; continue;
 }
 0x46a6cb => {
  { let v: u32 = 0xcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edi.wrapping_mul(1))); cpu.push(v); }
  let t = cpu.r32(0x479164u32); cpu.push(0x46a6de); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46a6ea; continue; }
  pc = 0x46a6e2; continue;
 }
 0x46a6e2 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esi), v); }
  pc = 0x46a676; continue;
 }
 0x46a6ea => {
  { let v: u32 = cpu.and32(cpu.r32(0x14u32.wrapping_add(cpu.esi)), 0x0u32); cpu.w32(0x14u32.wrapping_add(cpu.esi), v); }
  pc = 0x46a676; continue;
 }
 0x46a6f0 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x6u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0xau32.wrapping_add(cpu.esi), v); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0xffffffb0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u16 = 0x1u16; cpu.w16(0x8u32.wrapping_add(cpu.esi), v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edi.wrapping_mul(1))); cpu.push(v); }
  let t = cpu.r32(0x479168u32); cpu.push(0x46a71a); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x46a730; continue; }
  pc = 0x46a71e; continue;
 }
 0x46a71e => {
  let t = cpu.r32(0x479070u32); cpu.push(0x46a724); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46a72a); f_0046a40e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x46a672; continue;
 }
 0x46a730 => {
  { cpu.and8(cpu.r8(0xffffffb0u32.wrapping_add(cpu.ebp)), 0x1u8); }
  if cpu.zf { pc = 0x46a73e; continue; }
  pc = 0x46a736; continue;
 }
 0x46a736 => {
  { let v: u16 = cpu.r16(0x6u32.wrapping_add(cpu.esi)) | 0x124u16; cpu.w16(0x6u32.wrapping_add(cpu.esi), v); }
  pc = 0x46a744; continue;
 }
 0x46a73e => {
  { let v: u16 = cpu.r16(0x6u32.wrapping_add(cpu.esi)) | 0x1b6u16; cpu.w16(0x6u32.wrapping_add(cpu.esi), v); }
  pc = 0x46a744; continue;
 }
 0x46a744 => {
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffc4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x47916cu32); cpu.push(0x46a752); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46a672; continue; }
  pc = 0x46a75a; continue;
 }
 0x46a75a => {
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x479170u32); cpu.push(0x46a768); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46a672; continue; }
  pc = 0x46a770; continue;
 }
 0x46a770 => {
  { let v: u32 = cpu.r16(0xfffffff0u32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  { let v: u32 = cpu.ebx | 0xffffffffu32; cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r16(0xffffffeeu32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r16(0xffffffecu32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r16(0xffffffeau32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r16(0xffffffe6u32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r16(0xffffffe4u32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46a797); f_0046f019(cpu);
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x1cu32); cpu.esp = v; }
  { cpu.sub32(cpu.r32(0xffffffbcu32.wrapping_add(cpu.ebp)), cpu.edi); }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  if !cpu.zf { pc = 0x46a7a9; continue; }
  pc = 0x46a7a4; continue;
 }
 0x46a7a4 => {
  { cpu.sub32(cpu.r32(0xffffffc0u32.wrapping_add(cpu.ebp)), cpu.edi); }
  if cpu.zf { pc = 0x46a7fc; continue; }
  pc = 0x46a7a9; continue;
 }
 0x46a7a9 => {
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffbcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x47916cu32); cpu.push(0x46a7b7); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46a870; continue; }
  pc = 0x46a7bf; continue;
 }
 0x46a7bf => {
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x479170u32); cpu.push(0x46a7cd); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46a870; continue; }
  pc = 0x46a7d5; continue;
 }
 0x46a7d5 => {
  { let v: u32 = cpu.r16(0xfffffff0u32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r16(0xffffffeeu32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r16(0xffffffecu32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r16(0xffffffeau32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r16(0xffffffe6u32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r16(0xffffffe4u32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46a7f9); f_0046f019(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x1cu32); cpu.esp = v; }
  pc = 0x46a7fc; continue;
 }
 0x46a7fc => {
  { cpu.sub32(cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)), cpu.edi); }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esi), v); }
  if !cpu.zf { pc = 0x46a80e; continue; }
  pc = 0x46a804; continue;
 }
 0x46a804 => {
  { cpu.sub32(cpu.r32(0xffffffb8u32.wrapping_add(cpu.ebp)), cpu.edi); }
  if !cpu.zf { pc = 0x46a80e; continue; }
  pc = 0x46a809; continue;
 }
 0x46a809 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  pc = 0x46a859; continue;
 }
 0x46a80e => {
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffb4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x47916cu32); cpu.push(0x46a81c); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46a870; continue; }
  pc = 0x46a820; continue;
 }
 0x46a820 => {
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x479170u32); cpu.push(0x46a82e); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46a870; continue; }
  pc = 0x46a832; continue;
 }
 0x46a832 => {
  { let v: u32 = cpu.r16(0xfffffff0u32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r16(0xffffffeeu32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r16(0xffffffecu32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r16(0xffffffeau32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r16(0xffffffe6u32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r16(0xffffffe4u32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46a856); f_0046f019(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x1cu32); cpu.esp = v; }
  pc = 0x46a859; continue;
 }
 0x46a859 => {
  { let v: u8 = cpu.or8(cpu.r8(0x7u32.wrapping_add(cpu.esi)), 0x80u8); cpu.w8(0x7u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  pc = 0x46a676; continue;
 }
 0x46a870 => {
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x46a676; continue;
 }
 0x46a878 => {
  cpu.push(0x46a87d); f_0046a481(cpu);
  { let v: u32 = 0x9u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x46a886; continue;
 }
 0x46a886 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046a88a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46a88a); }
 let mut pc: u32 = 0x46a88a;
 loop { match pc {
 0x46a88a => {
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = 0x40u32; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x46a89d); f_0046a8a1(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046a8a1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46a8a1); }
 let mut pc: u32 = 0x46a8a1;
 loop { match pc {
 0x46a8a1 => {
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
  if cpu.zf { pc = 0x46a8c7; continue; }
  pc = 0x46a8be; continue;
 }
 0x46a8be => {
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0x10u8; cpu.w8(0xffffffffu32.wrapping_add(cpu.ebp), v); }
  pc = 0x46a8d2; continue;
 }
 0x46a8c7 => {
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0xffffffffu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x1u32; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x46a8d2; continue;
 }
 0x46a8d2 => {
  { let v: u32 = 0x8000u32; cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.ecx); }
  if !cpu.zf { pc = 0x46a8ec; continue; }
  pc = 0x46a8db; continue;
 }
 0x46a8db => {
  { cpu.and8(((cpu.ecx >> 8) as u8), 0x40u8); }
  if !cpu.zf { pc = 0x46a8e8; continue; }
  pc = 0x46a8e0; continue;
 }
 0x46a8e0 => {
  { cpu.sub32(cpu.r32(0x48a704u32), cpu.eax); }
  if cpu.zf { pc = 0x46a8ec; continue; }
  pc = 0x46a8e8; continue;
 }
 0x46a8e8 => {
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)) | 0x80u8; cpu.w8(0xffffffffu32.wrapping_add(cpu.ebp), v); }
  pc = 0x46a8ec; continue;
 }
 0x46a8ec => {
  { let v = 0x3u32; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.eax & cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.ebx); cpu.eax = v; }
  if cpu.zf { pc = 0x46a913; continue; }
  pc = 0x46a8f7; continue;
 }
 0x46a8f7 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x46a90a; continue; }
  pc = 0x46a8fa; continue;
 }
 0x46a8fa => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x46a9a5; continue; }
  pc = 0x46a901; continue;
 }
 0x46a901 => {
  { let v: u32 = 0xc0000000u32; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x46a91a; continue;
 }
 0x46a90a => {
  { let v: u32 = 0x40000000u32; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x46a91a; continue;
 }
 0x46a913 => {
  { let v: u32 = 0x80000000u32; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x46a91a; continue;
 }
 0x46a91a => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x10u32); }
  if cpu.zf { pc = 0x46a948; continue; }
  pc = 0x46a922; continue;
 }
 0x46a922 => {
  { cpu.sub32(cpu.eax, 0x20u32); }
  if cpu.zf { pc = 0x46a93f; continue; }
  pc = 0x46a927; continue;
 }
 0x46a927 => {
  { cpu.sub32(cpu.eax, 0x30u32); }
  if cpu.zf { pc = 0x46a936; continue; }
  pc = 0x46a92c; continue;
 }
 0x46a92c => {
  { cpu.sub32(cpu.eax, 0x40u32); }
  if !cpu.zf { pc = 0x46a9a5; continue; }
  pc = 0x46a931; continue;
 }
 0x46a931 => {
  { let v: u32 = cpu.esi; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x46a94b; continue;
 }
 0x46a936 => {
  { let v: u32 = 0x2u32; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x46a94b; continue;
 }
 0x46a93f => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x46a94b; continue;
 }
 0x46a948 => {
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x46a94b; continue;
 }
 0x46a94b => {
  { let v: u32 = 0x700u32; cpu.edx = v; }
  { let v: u32 = 0x400u32; cpu.eax = v; }
  { let v: u32 = cpu.ecx & cpu.edx; cpu.ecx = v; }
  { let v: u32 = 0x100u32; cpu.edi = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x46a991; continue; }
  pc = 0x46a960; continue;
 }
 0x46a960 => {
  if cpu.zf { pc = 0x46a98c; continue; }
  pc = 0x46a962; continue;
 }
 0x46a962 => {
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x46a98c; continue; }
  pc = 0x46a966; continue;
 }
 0x46a966 => {
  { cpu.sub32(cpu.ecx, cpu.edi); }
  if cpu.zf { pc = 0x46a983; continue; }
  pc = 0x46a96a; continue;
 }
 0x46a96a => {
  { cpu.sub32(cpu.ecx, 0x200u32); }
  if cpu.zf { pc = 0x46a9bf; continue; }
  pc = 0x46a972; continue;
 }
 0x46a972 => {
  { cpu.sub32(cpu.ecx, 0x300u32); }
  if !cpu.zf { pc = 0x46a9a5; continue; }
  pc = 0x46a97a; continue;
 }
 0x46a97a => {
  { let v: u32 = 0x2u32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x46a9cf; continue;
 }
 0x46a983 => {
  { let v: u32 = 0x4u32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x46a9cf; continue;
 }
 0x46a98c => {
  { let v: u32 = cpu.esi; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x46a9cf; continue;
 }
 0x46a991 => {
  { cpu.sub32(cpu.ecx, 0x500u32); }
  if cpu.zf { pc = 0x46a9c8; continue; }
  pc = 0x46a999; continue;
 }
 0x46a999 => {
  { cpu.sub32(cpu.ecx, 0x600u32); }
  if cpu.zf { pc = 0x46a9bf; continue; }
  pc = 0x46a9a1; continue;
 }
 0x46a9a1 => {
  { cpu.sub32(cpu.ecx, cpu.edx); }
  if cpu.zf { pc = 0x46a9c8; continue; }
  pc = 0x46a9a5; continue;
 }
 0x46a9a5 => {
  cpu.push(0x46a9aa); f_0046a481(cpu);
  { let v: u32 = 0x16u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x46a9b5); f_0046a48a(cpu);
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x46ab6b; continue;
 }
 0x46a9bf => {
  { let v: u32 = 0x5u32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x46a9cf; continue;
 }
 0x46a9c8 => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x46a9cf; continue;
 }
 0x46a9cf => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x80u32; cpu.esi = v; }
  { cpu.and32(cpu.edi, cpu.eax); }
  if cpu.zf { pc = 0x46a9ee; continue; }
  pc = 0x46a9db; continue;
 }
 0x46a9db => {
  { let v: u32 = cpu.r32(0x48a630u32); cpu.ecx = v; }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.and8((cpu.ecx as u8), 0x80u8); }
  if !cpu.zf { pc = 0x46a9ee; continue; }
  pc = 0x46a9eb; continue;
 }
 0x46a9eb => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x46a9ee; continue;
 }
 0x46a9ee => {
  { cpu.and8((cpu.eax as u8), 0x40u8); }
  if cpu.zf { pc = 0x46a9fc; continue; }
  pc = 0x46a9f2; continue;
 }
 0x46a9f2 => {
  { let v: u32 = cpu.esi | 0x4000000u32; cpu.esi = v; }
  { let v: u8 = cpu.r8(0xfffffff6u32.wrapping_add(cpu.ebp)) | 0x1u8; cpu.w8(0xfffffff6u32.wrapping_add(cpu.ebp), v); }
  pc = 0x46a9fc; continue;
 }
 0x46a9fc => {
  { cpu.and8(((cpu.eax >> 8) as u8), 0x10u8); }
  if cpu.zf { pc = 0x46aa03; continue; }
  pc = 0x46aa01; continue;
 }
 0x46aa01 => {
  { let v: u32 = cpu.esi | cpu.edi; cpu.esi = v; }
  pc = 0x46aa03; continue;
 }
 0x46aa03 => {
  { cpu.and8((cpu.eax as u8), 0x20u8); }
  if cpu.zf { pc = 0x46aa0f; continue; }
  pc = 0x46aa07; continue;
 }
 0x46aa07 => {
  { let v: u32 = cpu.esi | 0x8000000u32; cpu.esi = v; }
  pc = 0x46aa19; continue;
 }
 0x46aa0f => {
  { cpu.and8((cpu.eax as u8), 0x10u8); }
  if cpu.zf { pc = 0x46aa19; continue; }
  pc = 0x46aa13; continue;
 }
 0x46aa13 => {
  { let v: u32 = cpu.esi | 0x10000000u32; cpu.esi = v; }
  pc = 0x46aa19; continue;
 }
 0x46aa19 => {
  cpu.push(0x46aa1e); f_0046ed38(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.edi | 0xffffffffu32; cpu.edi = v; }
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if !cpu.zf { pc = 0x46aa41; continue; }
  pc = 0x46aa27; continue;
 }
 0x46aa27 => {
  cpu.push(0x46aa2c); f_0046a481(cpu);
  { let v: u32 = 0x18u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x46aa37); f_0046a48a(cpu);
  { let v: u32 = cpu.and32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x0u32); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x46ab6b; continue;
 }
 0x46aa41 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x479068u32); cpu.push(0x46aa5a); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.edi); }
  if !cpu.zf { pc = 0x46aa74; continue; }
  pc = 0x46aa60; continue;
 }
 0x46aa60 => {
  let t = cpu.r32(0x479070u32); cpu.push(0x46aa66); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46aa6c); f_0046a40e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  pc = 0x46ab62; continue;
 }
 0x46aa74 => {
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x479160u32); cpu.push(0x46aa7b); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x46aa88; continue; }
  pc = 0x46aa7f; continue;
 }
 0x46aa7f => {
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x479064u32); cpu.push(0x46aa86); cpu.call(t);
  pc = 0x46aa60; continue;
 }
 0x46aa88 => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x46aa93; continue; }
  pc = 0x46aa8d; continue;
 }
 0x46aa8d => {
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)) | 0x40u8; cpu.w8(0xffffffffu32.wrapping_add(cpu.ebp), v); }
  pc = 0x46aa9c; continue;
 }
 0x46aa93 => {
  { cpu.sub32(cpu.eax, 0x3u32); }
  if !cpu.zf { pc = 0x46aa9c; continue; }
  pc = 0x46aa98; continue;
 }
 0x46aa98 => {
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)) | 0x8u8; cpu.w8(0xffffffffu32.wrapping_add(cpu.ebp), v); }
  pc = 0x46aa9c; continue;
 }
 0x46aa9c => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x46aaa3); f_0046ee5b(cpu);
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 5u32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = 0x48ae20u32.wrapping_add(cpu.eax.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8) | 0x1u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xbu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 2u32); cpu.esi = v; }
  { let v: u8 = cpu.and8(cpu.r8(0xbu32.wrapping_add(cpu.ebp)), 0x48u8); cpu.w8(0xbu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  if !cpu.zf { pc = 0x46ab49; continue; }
  pc = 0x46aad1; continue;
 }
 0x46aad1 => {
  { cpu.and8((cpu.ecx as u8), 0x80u8); }
  if cpu.zf { pc = 0x46ab49; continue; }
  pc = 0x46aad6; continue;
 }
 0x46aad6 => {
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.ebp)), 0x2u8); }
  if cpu.zf { pc = 0x46ab49; continue; }
  pc = 0x46aadc; continue;
 }
 0x46aadc => {
  { let v = 0x2u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x46aae6); f_0046d45d(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x46ab0a; continue; }
  pc = 0x46aaf1; continue;
 }
 0x46aaf1 => {
  cpu.push(0x46aaf6); f_0046a48a(cpu);
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x83u32); }
  if cpu.zf { pc = 0x46ab49; continue; }
  pc = 0x46aafe; continue;
 }
 0x46aafe => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x46ab04); f_0046a517(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.or32(cpu.esi, 0xffffffffu32); cpu.esi = v; }
  pc = 0x46ab62; continue;
 }
 0x46ab0a => {
  { let v: u8 = cpu.r8(0x13u32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0x13u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x13u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x46ab1a); f_0046d21f(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x46ab37; continue; }
  pc = 0x46ab21; continue;
 }
 0x46ab21 => {
  { cpu.sub8(cpu.r8(0x13u32.wrapping_add(cpu.ebp)), 0x1au8); }
  if !cpu.zf { pc = 0x46ab37; continue; }
  pc = 0x46ab27; continue;
 }
 0x46ab27 => {
  { let v = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x46ab30); f_0046f0db(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x46aafe; continue; }
  pc = 0x46ab37; continue;
 }
 0x46ab37 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x46ab41); f_0046d45d(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x46aafe; continue; }
  pc = 0x46ab49; continue;
 }
 0x46ab49 => {
  { cpu.sub8(cpu.r8(0xbu32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x46ab60; continue; }
  pc = 0x46ab4f; continue;
 }
 0x46ab4f => {
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.ebp)), 0x8u8); }
  if cpu.zf { pc = 0x46ab60; continue; }
  pc = 0x46ab55; continue;
 }
 0x46ab55 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u8 = cpu.or8(cpu.r8(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))), 0x20u8); cpu.w8(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  pc = 0x46ab60; continue;
 }
 0x46ab60 => {
  { let v: u32 = cpu.ebx; cpu.esi = v; }
  pc = 0x46ab62; continue;
 }
 0x46ab62 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x46ab68); f_0046eff7(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x46ab6b; continue;
 }
 0x46ab6b => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046ab70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46ab70); }
 let mut pc: u32 = 0x46ab70;
 loop { match pc {
 0x46ab70 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.or32(cpu.ecx, cpu.ecx); cpu.ecx = v; }
  if cpu.zf { pc = 0x46ac6a; continue; }
  pc = 0x46ab81; continue;
 }
 0x46ab81 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = 0x48a6d8u32; cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.eax)), 0x0u32); }
  if !cpu.zf { pc = 0x46abe1; continue; }
  pc = 0x46ab93; continue;
 }
 0x46ab93 => {
  { let v: u8 = 0x41u8; cpu.ebx = (cpu.ebx & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u8 = 0x5au8; cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = 0x20u8; cpu.edx = (cpu.edx & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx); cpu.ecx = v; }
  pc = 0x46ab9c; continue;
 }
 0x46ab9c => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u8 = cpu.or8(((cpu.eax >> 8) as u8), ((cpu.eax >> 8) as u8)); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x46abc5; continue; }
  pc = 0x46aba4; continue;
 }
 0x46aba4 => {
  { let v: u8 = cpu.or8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x46abc5; continue; }
  pc = 0x46aba8; continue;
 }
 0x46aba8 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub8(((cpu.eax >> 8) as u8), ((cpu.ebx >> 8) as u8)); }
  if cpu.cf { pc = 0x46abb4; continue; }
  pc = 0x46abae; continue;
 }
 0x46abae => {
  { cpu.sub8(((cpu.eax >> 8) as u8), (cpu.ebx as u8)); }
  if (!cpu.cf && !cpu.zf) { pc = 0x46abb4; continue; }
  pc = 0x46abb2; continue;
 }
 0x46abb2 => {
  { let v: u8 = ((cpu.eax >> 8) as u8).wrapping_add(((cpu.edx >> 8) as u8)); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  pc = 0x46abb4; continue;
 }
 0x46abb4 => {
  { cpu.sub8((cpu.eax as u8), ((cpu.ebx >> 8) as u8)); }
  if cpu.cf { pc = 0x46abbe; continue; }
  pc = 0x46abb8; continue;
 }
 0x46abb8 => {
  { cpu.sub8((cpu.eax as u8), (cpu.ebx as u8)); }
  if (!cpu.cf && !cpu.zf) { pc = 0x46abbe; continue; }
  pc = 0x46abbc; continue;
 }
 0x46abbc => {
  { let v: u8 = (cpu.eax as u8).wrapping_add(((cpu.edx >> 8) as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x46abbe; continue;
 }
 0x46abbe => {
  { cpu.sub8(((cpu.eax >> 8) as u8), (cpu.eax as u8)); }
  if !cpu.zf { pc = 0x46abcf; continue; }
  pc = 0x46abc2; continue;
 }
 0x46abc2 => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { pc = 0x46ab9c; continue; }
  pc = 0x46abc5; continue;
 }
 0x46abc5 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.sub8(((cpu.eax >> 8) as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x46ac6a; continue; }
  pc = 0x46abcf; continue;
 }
 0x46abcf => {
  { let v: u32 = 0xffffffffu32; cpu.ecx = v; }
  if cpu.cf { pc = 0x46ac6a; continue; }
  pc = 0x46abda; continue;
 }
 0x46abda => {
  { let v: u32 = cpu.neg32(cpu.ecx); cpu.ecx = v; }
  pc = 0x46ac6a; continue;
 }
 0x46abe1 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x48ae08u32)); cpu.w32(0x48ae08u32, v); }
  { cpu.sub32(cpu.r32(0x48ae04u32), 0x0u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x46abf5; continue; }
  pc = 0x46abf1; continue;
 }
 0x46abf1 => {
  { let v = 0x0u32; cpu.push(v); }
  pc = 0x46ac0e; continue;
 }
 0x46abf5 => {
  { let v: u32 = cpu.dec32(cpu.r32(0x48ae08u32)); cpu.w32(0x48ae08u32, v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v = 0x13u32; cpu.push(v); }
  cpu.push(0x46ac05); f_0046eb88(cpu);
  { let v: u32 = 0x1u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  pc = 0x46ac0e; continue;
 }
 0x46ac0e => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.edi; cpu.edi = v; }
  pc = 0x46ac14; continue;
 }
 0x46ac14 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x46ac3f; continue; }
  pc = 0x46ac1c; continue;
 }
 0x46ac1c => {
  { let v: u32 = cpu.or32(cpu.ebx, cpu.ebx); cpu.ebx = v; }
  if cpu.zf { pc = 0x46ac3f; continue; }
  pc = 0x46ac20; continue;
 }
 0x46ac20 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x46ac2a); f_0046ec6d(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  cpu.push(0x46ac34); f_0046ec6d(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if !cpu.zf { pc = 0x46ac45; continue; }
  pc = 0x46ac3c; continue;
 }
 0x46ac3c => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { pc = 0x46ac14; continue; }
  pc = 0x46ac3f; continue;
 }
 0x46ac3f => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x46ac4e; continue; }
  pc = 0x46ac45; continue;
 }
 0x46ac45 => {
  { let v: u32 = 0xffffffffu32; cpu.ecx = v; }
  if cpu.cf { pc = 0x46ac4e; continue; }
  pc = 0x46ac4c; continue;
 }
 0x46ac4c => {
  { let v: u32 = cpu.neg32(cpu.ecx); cpu.ecx = v; }
  pc = 0x46ac4e; continue;
 }
 0x46ac4e => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x46ac5c; continue; }
  pc = 0x46ac53; continue;
 }
 0x46ac53 => {
  { let v: u32 = cpu.dec32(cpu.r32(0x48ae08u32)); cpu.w32(0x48ae08u32, v); }
  pc = 0x46ac6a; continue;
 }
 0x46ac5c => {
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v = 0x13u32; cpu.push(v); }
  cpu.push(0x46ac65); f_0046ebe9(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  pc = 0x46ac6a; continue;
 }
 0x46ac6a => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046ac71(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46ac71); }
 let mut pc: u32 = 0x46ac71;
 loop { match pc {
 0x46ac71 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0x48a6e0u32), cpu.ebx); }
  if !cpu.zf { pc = 0x46ac8f; continue; }
  pc = 0x46ac7c; continue;
 }
 0x46ac7c => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x61u32); }
  if (cpu.sf != cpu.of) { pc = 0x46acde; continue; }
  pc = 0x46ac85; continue;
 }
 0x46ac85 => {
  { cpu.sub32(cpu.eax, 0x7au32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x46acde; continue; }
  pc = 0x46ac8a; continue;
 }
 0x46ac8a => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x20u32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46ac8f => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x48ae08u32; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x479158u32); cpu.push(0x46ac9d); cpu.call(t);
  { cpu.sub32(cpu.r32(0x48ae04u32), cpu.ebx); }
  { let v: u32 = cpu.r32(0x47915cu32); cpu.edi = v; }
  if cpu.zf { pc = 0x46acb9; continue; }
  pc = 0x46acab; continue;
 }
 0x46acab => {
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x46acae); cpu.call(t);
  { let v = 0x13u32; cpu.push(v); }
  cpu.push(0x46acb5); f_0046eb88(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x46acb9; continue;
 }
 0x46acb9 => {
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x46acc2); f_0046ace0(cpu);
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x46acd5; continue; }
  pc = 0x46accb; continue;
 }
 0x46accb => {
  { let v = 0x13u32; cpu.push(v); }
  cpu.push(0x46acd2); f_0046ebe9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x46acd8; continue;
 }
 0x46acd5 => {
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x46acd8); cpu.call(t);
  pc = 0x46acd8; continue;
 }
 0x46acd8 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x46acde; continue;
 }
 0x46acde => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046ace0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46ace0); }
 let mut pc: u32 = 0x46ace0;
 loop { match pc {
 0x46ace0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { cpu.sub32(cpu.r32(0x48a6e0u32), 0x0u32); }
  { let v = cpu.ebx; cpu.push(v); }
  if !cpu.zf { pc = 0x46ad0b; continue; }
  pc = 0x46acee; continue;
 }
 0x46acee => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x61u32); }
  if (cpu.sf != cpu.of) { pc = 0x46ada9; continue; }
  pc = 0x46acfa; continue;
 }
 0x46acfa => {
  { cpu.sub32(cpu.eax, 0x7au32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x46ada9; continue; }
  pc = 0x46ad03; continue;
 }
 0x46ad03 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x20u32); cpu.eax = v; }
  pc = 0x46ada9; continue;
 }
 0x46ad0b => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0x100u32); }
  if (cpu.sf == cpu.of) { pc = 0x46ad3e; continue; }
  pc = 0x46ad16; continue;
 }
 0x46ad16 => {
  { cpu.sub32(cpu.r32(0x482accu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x46ad2b; continue; }
  pc = 0x46ad1f; continue;
 }
 0x46ad1f => {
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x46ad27); f_0046f424(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x46ad36; continue;
 }
 0x46ad2b => {
  { let v: u32 = cpu.r32(0x4828c0u32); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x2u32; cpu.eax = v; }
  pc = 0x46ad36; continue;
 }
 0x46ad36 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x46ad3e; continue; }
  pc = 0x46ad3a; continue;
 }
 0x46ad3a => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  pc = 0x46ada9; continue;
 }
 0x46ad3e => {
  { let v: u32 = cpu.r32(0x4828c0u32); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 8u32); cpu.eax = v; }
  { let v: u32 = (cpu.eax as u8) as u32; cpu.ecx = v; }
  { cpu.and8(cpu.r8(0x1u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(2))), 0x80u8); }
  if cpu.zf { pc = 0x46ad61; continue; }
  pc = 0x46ad53; continue;
 }
 0x46ad53 => {
  { let v: u8 = cpu.r8(0xau32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0xau32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x9u32.wrapping_add(cpu.ebp), v); }
  { let v = 0x2u32; cpu.push(v); }
  pc = 0x46ad6a; continue;
 }
 0x46ad61 => {
  { let v: u8 = cpu.r8(0x9u32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0x9u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v = 0x1u32; cpu.push(v); }
  pc = 0x46ad6a; continue;
 }
 0x46ad6a => {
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
  { let v = cpu.r32(0x48a6e0u32); cpu.push(v); }
  cpu.push(0x46ad8a); f_0046f200(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x20u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46ad3a; continue; }
  pc = 0x46ad91; continue;
 }
 0x46ad91 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x46ad9c; continue; }
  pc = 0x46ad96; continue;
 }
 0x46ad96 => {
  { let v: u32 = cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  pc = 0x46ada9; continue;
 }
 0x46ad9c => {
  { let v: u32 = cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  { let v: u32 = cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)) as u32; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 8u32); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.ecx); cpu.eax = v; }
  pc = 0x46ada9; continue;
 }
 0x46ada9 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046adb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46adb0); }
 let mut pc: u32 = 0x46adb0;
 loop { match pc {
 0x46adb0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  if cpu.ecx == 0 { pc = 0x46ade1; continue; }
  pc = 0x46adbb; continue;
 }
 0x46adbb => {
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.neg32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.ebx); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { cpu.cmps(1, 1); }
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.sub8((cpu.eax as u8), cpu.r8(0xffffffffu32.wrapping_add(cpu.edi))); }
  if (!cpu.cf && !cpu.zf) { pc = 0x46addf; continue; }
  pc = 0x46addb; continue;
 }
 0x46addb => {
  if cpu.zf { pc = 0x46ade1; continue; }
  pc = 0x46addd; continue;
 }
 0x46addd => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  pc = 0x46addf; continue;
 }
 0x46addf => {
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  pc = 0x46ade1; continue;
 }
 0x46ade1 => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046ade8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46ade8); }
 let mut pc: u32 = 0x46ade8;
 loop { match pc {
 0x46ade8 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi | 0xffffffffu32; cpu.edi = v; }
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.esi)), 0x40u8); }
  if cpu.zf { pc = 0x46adfd; continue; }
  pc = 0x46adf7; continue;
 }
 0x46adf7 => {
  { let v: u32 = cpu.and32(cpu.r32(0xcu32.wrapping_add(cpu.esi)), 0x0u32); cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x46ae14; continue;
 }
 0x46adfd => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x46ae03); f_0046caf0(cpu);
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x46ae09); f_0046ae19(cpu);
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  cpu.push(0x46ae11); f_0046cb42(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  pc = 0x46ae14; continue;
 }
 0x46ae14 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046ae19(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46ae19); }
 let mut pc: u32 = 0x46ae19;
 loop { match pc {
 0x46ae19 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi | 0xffffffffu32; cpu.edi = v; }
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.esi)), 0x83u8); }
  if cpu.zf { pc = 0x46ae5c; continue; }
  pc = 0x46ae28; continue;
 }
 0x46ae28 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x46ae2e); f_0046d71b(cpu);
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  cpu.push(0x46ae36); f_0046f499(cpu);
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x46ae3e); f_0046a517(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x46ae4a; continue; }
  pc = 0x46ae45; continue;
 }
 0x46ae45 => {
  { let v: u32 = cpu.edi | 0xffffffffu32; cpu.edi = v; }
  pc = 0x46ae5c; continue;
 }
 0x46ae4a => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46ae5c; continue; }
  pc = 0x46ae51; continue;
 }
 0x46ae51 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46ae57); f_0046c09b(cpu);
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi)) & 0x0u32; cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x46ae5c; continue;
 }
 0x46ae5c => {
  { let v: u32 = cpu.and32(cpu.r32(0xcu32.wrapping_add(cpu.esi)), 0x0u32); cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046ae65(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46ae65); }
 let mut pc: u32 = 0x46ae65;
 loop { match pc {
 0x46ae65 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x46ae71); f_0046caf0(cpu);
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x46ae82); f_0046ae94(cpu);
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  cpu.push(0x46ae8c); f_0046cb42(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046ae94(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46ae94); }
 let mut pc: u32 = 0x46ae94;
 loop { match pc {
 0x46ae94 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.imul2_32(cpu.edi, cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = cpu.edi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x46aeb8; continue; }
  pc = 0x46aeb1; continue;
 }
 0x46aeb1 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x46af61; continue;
 }
 0x46aeb8 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { cpu.and16(cpu.r16(0xcu32.wrapping_add(cpu.esi)), 0x10cu16); }
  if cpu.zf { pc = 0x46aecb; continue; }
  pc = 0x46aec3; continue;
 }
 0x46aec3 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  pc = 0x46aed7; continue;
 }
 0x46aecb => {
  { let v: u32 = 0x1000u32; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  pc = 0x46aed7; continue;
 }
 0x46aed4 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  pc = 0x46aed7; continue;
 }
 0x46aed7 => {
  { cpu.and16(cpu.r16(0xcu32.wrapping_add(cpu.esi)), 0x10cu16); }
  if cpu.zf { pc = 0x46af09; continue; }
  pc = 0x46aedf; continue;
 }
 0x46aedf => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46af09; continue; }
  pc = 0x46aee6; continue;
 }
 0x46aee6 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  if cpu.cf { pc = 0x46aeee; continue; }
  pc = 0x46aeec; continue;
 }
 0x46aeec => {
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x46aeee; continue;
 }
 0x46aeee => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x46aef7); f_0046d8b0(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)).wrapping_sub(cpu.edi); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)).wrapping_sub(cpu.edi); cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)).wrapping_add(cpu.edi); cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ebx.wrapping_add(cpu.edi); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  pc = 0x46af54; continue;
 }
 0x46af09 => {
  { cpu.sub32(cpu.ecx, cpu.r32(0x14u32.wrapping_add(cpu.ebp))); }
  if cpu.cf { pc = 0x46af3c; continue; }
  pc = 0x46af0e; continue;
 }
 0x46af0e => {
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.ebp)), 0x0u32); }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  if cpu.zf { pc = 0x46af1f; continue; }
  pc = 0x46af16; continue;
 }
 0x46af16 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.div32(v); }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  pc = 0x46af1f; continue;
 }
 0x46af1f => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x46af29); f_0046d1ba(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46af66; continue; }
  pc = 0x46af30; continue;
 }
 0x46af30 => {
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x46af6c; continue; }
  pc = 0x46af35; continue;
 }
 0x46af35 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)).wrapping_sub(cpu.eax); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx.wrapping_add(cpu.eax); cpu.ebx = v; }
  pc = 0x46af54; continue;
 }
 0x46af3c => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x46af42); f_0046f4c4(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x46af70; continue; }
  pc = 0x46af48; continue;
 }
 0x46af48 => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0x8u32.wrapping_add(cpu.ebp))); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  pc = 0x46af54; continue;
 }
 0x46af54 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x46aed4; continue; }
  pc = 0x46af5e; continue;
 }
 0x46af5e => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x46af61; continue;
 }
 0x46af61 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46af66 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)) | 0x10u32; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x46af70; continue;
 }
 0x46af6c => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)) | 0x20u32; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x46af70; continue;
 }
 0x46af70 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.r32(0x8u32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.div32(v); }
  pc = 0x46af61; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046af7c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46af7c); }
 let mut pc: u32 = 0x46af7c;
 loop { match pc {
 0x46af7c => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x46af82); f_0046f710(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x46af8a; continue; }
  pc = 0x46af88; continue;
 }
 0x46af88 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46af8a => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x46af9d); f_0046f5a0(cpu);
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  cpu.push(0x46afa5); f_0046cb42(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046afad(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46afad); }
 let mut pc: u32 = 0x46afad;
 loop { match pc {
 0x46afad => {
  { let v = 0x40u32; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x46afbc); f_0046af7c(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046afc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46afc0); }
 let mut pc: u32 = 0x46afc0;
 loop { match pc {
 0x46afc0 => {
  { let v = cpu.ecx; cpu.push(v); }
  { cpu.sub32(cpu.eax, 0x1000u32); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  if cpu.cf { pc = 0x46afe0; continue; }
  pc = 0x46afcc; continue;
 }
 0x46afcc => {
  { let v: u32 = cpu.ecx.wrapping_sub(0x1000u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(0x1000u32); cpu.eax = v; }
  { cpu.and32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), cpu.eax); }
  { cpu.sub32(cpu.eax, 0x1000u32); }
  if !cpu.cf { pc = 0x46afcc; continue; }
  pc = 0x46afe0; continue;
 }
 0x46afe0 => {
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
pub fn f_0046aff0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46aff0); }
 let mut pc: u32 = 0x46aff0;
 loop { match pc {
 0x46aff0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x46affb); f_0046fa98(cpu);
  cpu.push(0x46b000); f_0046b00d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b00d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b00d); }
 let mut pc: u32 = 0x46b00d;
 loop { match pc {
 0x46b00d => {
  { let v = cpu.edx; cpu.push(v); }
  {  }
  { let v = cpu.fpu_control; cpu.w16(0x0u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x46b081; continue; }
  pc = 0x46b014; continue;
 }
 0x46b014 => {
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.esp)), 0x27fu16); }
  if cpu.zf { pc = 0x46b021; continue; }
  pc = 0x46b01c; continue;
 }
 0x46b01c => {
  cpu.push(0x46b021); f_0046fa25(cpu);
  pc = 0x46b021; continue;
 }
 0x46b021 => {
  { cpu.sub32(cpu.eax, 0x3ff00000u32); }
  if !cpu.cf { pc = 0x46b053; continue; }
  pc = 0x46b028; continue;
 }
 0x46b028 => {
  { cpu.fpush(1.0); }
  { let v = cpu.st(0) + cpu.st(1); cpu.set_st(0, v); }
  { cpu.fpush(1.0); }
  { let v = cpu.st(0) - cpu.st(2); cpu.set_st(0, v); }
  { let v = cpu.st(1) * cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0).sqrt(); cpu.set_st(0, v); }
  { let v = cpu.st(1).atan2(cpu.st(0)); cpu.fpop(); cpu.set_st(0, v); }
  pc = 0x46b036; continue;
 }
 0x46b036 => {
  { cpu.sub32(cpu.r32(0x48a61cu32), 0x0u32); }
  if !cpu.zf { pc = 0x46faae; continue; }
  pc = 0x46b043; continue;
 }
 0x46b043 => {
  { let v: u32 = 0xeu32; cpu.edx = v; }
  { let v: u32 = 0x482370u32; cpu.ecx = v; }
  pc = 0x46fabb; continue;
 }
 0x46b053 => {
  if (!cpu.cf && !cpu.zf) { pc = 0x46b08f; continue; }
  pc = 0x46b055; continue;
 }
 0x46b055 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0xfffffu32; cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.r32(0x8u32.wrapping_add(cpu.esp))); cpu.eax = v; }
  if !cpu.zf { pc = 0x46b08f; continue; }
  pc = 0x46b066; continue;
 }
 0x46b066 => {
  { let v: u32 = cpu.and32(cpu.ecx, 0x80000000u32); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf80(0x482aeau32); cpu.fpush(v); }
  if cpu.zf { pc = 0x46b036; continue; }
  pc = 0x46b076; continue;
 }
 0x46b076 => {
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  pc = 0x46b036; continue;
 }
 0x46b07a => {
  cpu.push(0x46b07f); f_0046fa3c(cpu);
  pc = 0x46b09c; continue;
 }
 0x46b081 => {
  { cpu.and32(cpu.eax, 0xfffffu32); }
  if !cpu.zf { pc = 0x46b07a; continue; }
  pc = 0x46b088; continue;
 }
 0x46b088 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esp)), 0x0u32); }
  if !cpu.zf { pc = 0x46b07a; continue; }
  pc = 0x46b08f; continue;
 }
 0x46b08f => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf80(0x482ae0u32); cpu.fpush(v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x46b09c; continue;
 }
 0x46b09c => {
  { cpu.sub32(cpu.r32(0x48a61cu32), 0x0u32); }
  if !cpu.zf { pc = 0x46faae; continue; }
  pc = 0x46b0a9; continue;
 }
 0x46b0a9 => {
  { let v: u32 = 0xeu32; cpu.edx = v; }
  { let v: u32 = 0x482370u32; cpu.ecx = v; }
  cpu.push(0x46b0b9); f_0046f9c7(cpu);
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46faae => {
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.esp)), 0x27fu16); }
  if cpu.zf { pc = 0x46fab9; continue; }
  pc = 0x46fab6; continue;
 }
 0x46fab6 => {
  { cpu.fpu_control = cpu.r16(0x0u32.wrapping_add(cpu.esp)); }
  pc = 0x46fab9; continue;
 }
 0x46fab9 => {
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46fabb => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), 0x27fu16); }
  if cpu.zf { pc = 0x46fae3; continue; }
  pc = 0x46fac5; continue;
 }
 0x46fac5 => {
  { let v: u16 = cpu.and16((cpu.eax as u16), 0x20u16); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  if cpu.zf { pc = 0x46fae0; continue; }
  pc = 0x46facb; continue;
 }
 0x46facb => {
  {  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v: u16 = cpu.and16((cpu.eax as u16), 0x20u16); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  if cpu.zf { pc = 0x46fae0; continue; }
  pc = 0x46fad4; continue;
 }
 0x46fad4 => {
  { let v: u32 = 0x8u32; cpu.eax = v; }
  cpu.push(0x46fade); f_0046f9c7(cpu);
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46fae0 => {
  { cpu.fpu_control = cpu.r16(0x0u32.wrapping_add(cpu.esp)); }
  pc = 0x46fae3; continue;
 }
 0x46fae3 => {
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b0bb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b0bb); }
 let mut pc: u32 = 0x46b0bb;
 loop { match pc {
 0x46b0bb => {
  { let v: u32 = cpu.r32(0xau32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u16 = (cpu.eax as u16) & 0x7ff0u16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), 0x7ff0u16); }
  { let v: u8 = (!cpu.zf) as u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b0cf(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b0cf); }
 let mut pc: u32 = 0x46b0cf;
 loop { match pc {
 0x46b0cf => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0xeu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x7ff0u32; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx & cpu.ecx; cpu.edx = v; }
  { cpu.sub16((cpu.edx as u16), (cpu.ecx as u16)); }
  if !cpu.zf { pc = 0x46b10f; continue; }
  pc = 0x46b0e3; continue;
 }
 0x46b0e3 => {
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x46b0f0); f_0046fbc5(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x46b108; continue; }
  pc = 0x46b0f5; continue;
 }
 0x46b0f5 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x46b104; continue; }
  pc = 0x46b0f8; continue;
 }
 0x46b0f8 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x46b100; continue; }
  pc = 0x46b0fb; continue;
 }
 0x46b0fb => {
  { let v = 0x1u32; cpu.push(v); }
  pc = 0x46b0fd; continue;
 }
 0x46b0fd => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46b100 => {
  { let v = 0x2u32; cpu.push(v); }
  pc = 0x46b0fd; continue;
 }
 0x46b104 => {
  { let v = 0x4u32; cpu.push(v); }
  pc = 0x46b0fd; continue;
 }
 0x46b108 => {
  { let v: u32 = 0x200u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46b10f => {
  { let v: u32 = cpu.eax & 0x8000u32; cpu.eax = v; }
  { cpu.and16((cpu.edx as u16), (cpu.edx as u16)); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  if !cpu.zf { pc = 0x46b139; continue; }
  pc = 0x46b11b; continue;
 }
 0x46b11b => {
  { cpu.and32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0xfffffu32); }
  if !cpu.zf { pc = 0x46b12a; continue; }
  pc = 0x46b124; continue;
 }
 0x46b124 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x46b139; continue; }
  pc = 0x46b12a; continue;
 }
 0x46b12a => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) & 0x90u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.add32(cpu.eax, 0x80u32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46b139 => {
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x479610u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  if !cpu.zf { pc = 0x46b154; continue; }
  pc = 0x46b149; continue;
 }
 0x46b149 => {
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) & 0xe0u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.add32(cpu.eax, 0x40u32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46b154 => {
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) & 0x8u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.add32(cpu.eax, 0x100u32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b170(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b170); }
 let mut pc: u32 = 0x46b170;
 loop { match pc {
 0x46b170 => {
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
  if (cpu.cf || cpu.zf) { pc = 0x46b190; continue; }
  pc = 0x46b188; continue;
 }
 0x46b188 => {
  { cpu.sub32(cpu.edi, cpu.eax); }
  if cpu.cf { pc = 0x46b308; continue; }
  pc = 0x46b190; continue;
 }
 0x46b190 => {
  { cpu.and32(cpu.edi, 0x3u32); }
  if !cpu.zf { pc = 0x46b1ac; continue; }
  pc = 0x46b198; continue;
 }
 0x46b198 => {
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx & 0x3u32; cpu.edx = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x46b1cc; continue; }
  pc = 0x46b1a3; continue;
 }
 0x46b1a3 => {
  { cpu.movs(4, true); }
  pc = cpu.r32(0x46b2b8u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x46b1ac => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = 0x3u32; cpu.edx = v; }
  { let v: u32 = cpu.sub32(cpu.ecx, 0x4u32); cpu.ecx = v; }
  if cpu.cf { pc = 0x46b1c4; continue; }
  pc = 0x46b1b8; continue;
 }
 0x46b1b8 => {
  { let v: u32 = cpu.eax & 0x3u32; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.eax); cpu.ecx = v; }
  pc = cpu.r32(0x46b1d0u32.wrapping_add(cpu.eax.wrapping_mul(4))); continue;
 }
 0x46b1c4 => {
  pc = cpu.r32(0x46b2c8u32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x46b1cc => {
  pc = cpu.r32(0x46b24cu32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x46b1e0 => {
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
  if cpu.cf { pc = 0x46b1cc; continue; }
  pc = 0x46b200; continue;
 }
 0x46b200 => {
  { cpu.movs(4, true); }
  pc = cpu.r32(0x46b2b8u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x46b20c => {
  { let v: u32 = cpu.edx & cpu.ecx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x2u32); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x46b1cc; continue; }
  pc = 0x46b226; continue;
 }
 0x46b226 => {
  { cpu.movs(4, true); }
  pc = cpu.r32(0x46b2b8u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x46b230 => {
  { let v: u32 = cpu.edx & cpu.ecx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x46b1cc; continue; }
  pc = 0x46b240; continue;
 }
 0x46b240 => {
  { cpu.movs(4, true); }
  pc = cpu.r32(0x46b2b8u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x46b26c => {
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe4u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x46b274; continue;
 }
 0x46b274 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x46b27c; continue;
 }
 0x46b27c => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffecu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x46b284; continue;
 }
 0x46b284 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x46b28c; continue;
 }
 0x46b28c => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x46b294; continue;
 }
 0x46b294 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x46b29c; continue;
 }
 0x46b29c => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.edi, cpu.eax); cpu.edi = v; }
  pc = 0x46b2af; continue;
 }
 0x46b2af => {
  pc = cpu.r32(0x46b2b8u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x46b2c8 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46b2d0 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46b2dc => {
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
 0x46b2f0 => {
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
 0x46b308 => {
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.esi = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.edi.wrapping_mul(1)); cpu.edi = v; }
  { cpu.and32(cpu.edi, 0x3u32); }
  if !cpu.zf { pc = 0x46b33c; continue; }
  pc = 0x46b318; continue;
 }
 0x46b318 => {
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx & 0x3u32; cpu.edx = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x46b330; continue; }
  pc = 0x46b323; continue;
 }
 0x46b323 => {
  { cpu.df = true; }
  { cpu.movs(4, true); }
  { cpu.df = false; }
  pc = cpu.r32(0x46b450u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x46b330 => {
  { let v: u32 = cpu.neg32(cpu.ecx); cpu.ecx = v; }
  pc = cpu.r32(0x46b400u32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x46b33c => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = 0x3u32; cpu.edx = v; }
  { cpu.sub32(cpu.ecx, 0x4u32); }
  if cpu.cf { pc = 0x46b354; continue; }
  pc = 0x46b348; continue;
 }
 0x46b348 => {
  { let v: u32 = cpu.eax & 0x3u32; cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.ecx, cpu.eax); cpu.ecx = v; }
  pc = cpu.r32(0x46b358u32.wrapping_add(cpu.eax.wrapping_mul(4))); continue;
 }
 0x46b354 => {
  pc = cpu.r32(0x46b450u32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x46b368 => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & cpu.ecx; cpu.edx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x46b330; continue; }
  pc = 0x46b37a; continue;
 }
 0x46b37a => {
  { cpu.df = true; }
  { cpu.movs(4, true); }
  { cpu.df = false; }
  pc = cpu.r32(0x46b450u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x46b388 => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & cpu.ecx; cpu.edx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.esi.wrapping_sub(0x2u32); cpu.esi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(0x2u32); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x46b330; continue; }
  pc = 0x46b3a4; continue;
 }
 0x46b3a4 => {
  { cpu.df = true; }
  { cpu.movs(4, true); }
  { cpu.df = false; }
  pc = cpu.r32(0x46b450u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x46b3b0 => {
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
  if cpu.cf { pc = 0x46b330; continue; }
  pc = 0x46b3d6; continue;
 }
 0x46b3d6 => {
  { cpu.df = true; }
  { cpu.movs(4, true); }
  { cpu.df = false; }
  pc = cpu.r32(0x46b450u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x46b404 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x46b40c; continue;
 }
 0x46b40c => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x46b414; continue;
 }
 0x46b414 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x46b41c; continue;
 }
 0x46b41c => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x46b424; continue;
 }
 0x46b424 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x46b42c; continue;
 }
 0x46b42c => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x46b434; continue;
 }
 0x46b434 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.edi, cpu.eax); cpu.edi = v; }
  pc = 0x46b447; continue;
 }
 0x46b447 => {
  pc = cpu.r32(0x46b450u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x46b460 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46b468 => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46b478 => {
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
 0x46b48c => {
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
pub fn f_0046b4b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b4b0); }
 let mut pc: u32 = 0x46b4b0;
 loop { match pc {
 0x46b4b0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x46b4bb); f_0046fa98(cpu);
  cpu.push(0x46b4c0); f_0046b4cd(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b4cd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b4cd); }
 let mut pc: u32 = 0x46b4cd;
 loop { match pc {
 0x46b4cd => {
  { let v = cpu.edx; cpu.push(v); }
  {  }
  { let v = cpu.fpu_control; cpu.w16(0x0u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x46b541; continue; }
  pc = 0x46b4d4; continue;
 }
 0x46b4d4 => {
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.esp)), 0x27fu16); }
  if cpu.zf { pc = 0x46b4e1; continue; }
  pc = 0x46b4dc; continue;
 }
 0x46b4dc => {
  cpu.push(0x46b4e1); f_0046fa25(cpu);
  pc = 0x46b4e1; continue;
 }
 0x46b4e1 => {
  { cpu.sub32(cpu.eax, 0x3ff00000u32); }
  if !cpu.cf { pc = 0x46b515; continue; }
  pc = 0x46b4e8; continue;
 }
 0x46b4e8 => {
  { cpu.fpush(1.0); }
  { let v = cpu.st(0) + cpu.st(1); cpu.set_st(0, v); }
  { cpu.fpush(1.0); }
  { let v = cpu.st(0) - cpu.st(2); cpu.set_st(0, v); }
  { let v = cpu.st(1) * cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0).sqrt(); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(1).atan2(cpu.st(0)); cpu.fpop(); cpu.set_st(0, v); }
  pc = 0x46b4f8; continue;
 }
 0x46b4f8 => {
  { cpu.sub32(cpu.r32(0x48a61cu32), 0x0u32); }
  if !cpu.zf { pc = 0x46faae; continue; }
  pc = 0x46b505; continue;
 }
 0x46b505 => {
  { let v: u32 = 0xdu32; cpu.edx = v; }
  { let v: u32 = 0x482380u32; cpu.ecx = v; }
  pc = 0x46fabb; continue;
 }
 0x46b515 => {
  if (!cpu.cf && !cpu.zf) { pc = 0x46b54f; continue; }
  pc = 0x46b517; continue;
 }
 0x46b517 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0xfffffu32; cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.r32(0x8u32.wrapping_add(cpu.esp))); cpu.eax = v; }
  if !cpu.zf { pc = 0x46b54f; continue; }
  pc = 0x46b528; continue;
 }
 0x46b528 => {
  { let v: u32 = cpu.and32(cpu.ecx, 0x80000000u32); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  if cpu.zf { pc = 0x46b536; continue; }
  pc = 0x46b532; continue;
 }
 0x46b532 => {
  { cpu.fpush(std::f64::consts::PI); }
  pc = 0x46b4f8; continue;
 }
 0x46b536 => {
  { cpu.fpush(0.0); }
  pc = 0x46b4f8; continue;
 }
 0x46b53a => {
  cpu.push(0x46b53f); f_0046fa3c(cpu);
  pc = 0x46b55c; continue;
 }
 0x46b541 => {
  { cpu.and32(cpu.eax, 0xfffffu32); }
  if !cpu.zf { pc = 0x46b53a; continue; }
  pc = 0x46b548; continue;
 }
 0x46b548 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esp)), 0x0u32); }
  if !cpu.zf { pc = 0x46b53a; continue; }
  pc = 0x46b54f; continue;
 }
 0x46b54f => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf80(0x482ae0u32); cpu.fpush(v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x46b55c; continue;
 }
 0x46b55c => {
  { cpu.sub32(cpu.r32(0x48a61cu32), 0x0u32); }
  if !cpu.zf { pc = 0x46faae; continue; }
  pc = 0x46b569; continue;
 }
 0x46b569 => {
  { let v: u32 = 0xdu32; cpu.edx = v; }
  { let v: u32 = 0x482380u32; cpu.ecx = v; }
  cpu.push(0x46b579); f_0046f9c7(cpu);
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46faae => {
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.esp)), 0x27fu16); }
  if cpu.zf { pc = 0x46fab9; continue; }
  pc = 0x46fab6; continue;
 }
 0x46fab6 => {
  { cpu.fpu_control = cpu.r16(0x0u32.wrapping_add(cpu.esp)); }
  pc = 0x46fab9; continue;
 }
 0x46fab9 => {
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46fabb => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), 0x27fu16); }
  if cpu.zf { pc = 0x46fae3; continue; }
  pc = 0x46fac5; continue;
 }
 0x46fac5 => {
  { let v: u16 = cpu.and16((cpu.eax as u16), 0x20u16); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  if cpu.zf { pc = 0x46fae0; continue; }
  pc = 0x46facb; continue;
 }
 0x46facb => {
  {  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v: u16 = cpu.and16((cpu.eax as u16), 0x20u16); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  if cpu.zf { pc = 0x46fae0; continue; }
  pc = 0x46fad4; continue;
 }
 0x46fad4 => {
  { let v: u32 = 0x8u32; cpu.eax = v; }
  cpu.push(0x46fade); f_0046f9c7(cpu);
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46fae0 => {
  { cpu.fpu_control = cpu.r16(0x0u32.wrapping_add(cpu.esp)); }
  pc = 0x46fae3; continue;
 }
 0x46fae3 => {
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b57b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b57b); }
 let mut pc: u32 = 0x46b57b;
 loop { match pc {
 0x46b57b => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = 0x42u32; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46b5a7); f_00470546(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  if cpu.sf { pc = 0x46b5b9; continue; }
  pc = 0x46b5b1; continue;
 }
 0x46b5b1 => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u8 = cpu.and8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x46b5c6; continue;
 }
 0x46b5b9 => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x46b5c4); f_0047042e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x46b5c6; continue;
 }
 0x46b5c6 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b5cb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b5cb); }
 let mut pc: u32 = 0x46b5cb;
 loop { match pc {
 0x46b5cb => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = 0x42u32; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x7fffffffu32; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46b5f8); f_00470546(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  if cpu.sf { pc = 0x46b60a; continue; }
  pc = 0x46b602; continue;
 }
 0x46b602 => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u8 = cpu.and8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x46b617; continue;
 }
 0x46b60a => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x46b615); f_0047042e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x46b617; continue;
 }
 0x46b617 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b61c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b61c); }
 let mut pc: u32 = 0x46b61c;
 loop { match pc {
 0x46b61c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = 0x42u32; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = 0x7fffffffu32; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46b64a); f_00470546(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  if cpu.sf { pc = 0x46b65c; continue; }
  pc = 0x46b654; continue;
 }
 0x46b654 => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u8 = cpu.and8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x46b669; continue;
 }
 0x46b65c => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x46b667); f_0047042e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x46b669; continue;
 }
 0x46b669 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b66e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b66e); }
 let mut pc: u32 = 0x46b66e;
 loop { match pc {
 0x46b66e => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x48ae08u32; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x479158u32); cpu.push(0x46b680); cpu.call(t);
  { let v: u32 = cpu.r32(0x47915cu32); cpu.edi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0x48ae04u32), cpu.ebx); }
  if cpu.zf { pc = 0x46b69e; continue; }
  pc = 0x46b690; continue;
 }
 0x46b690 => {
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x46b693); cpu.call(t);
  { let v = 0x13u32; cpu.push(v); }
  cpu.push(0x46b69a); f_0046eb88(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x46b69e; continue;
 }
 0x46b69e => {
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x46b6ac); f_0046b6cb(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x46b6c0; continue; }
  pc = 0x46b6b6; continue;
 }
 0x46b6b6 => {
  { let v = 0x13u32; cpu.push(v); }
  cpu.push(0x46b6bd); f_0046ebe9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x46b6c3; continue;
 }
 0x46b6c0 => {
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x46b6c3); cpu.call(t);
  pc = 0x46b6c3; continue;
 }
 0x46b6c3 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b6cb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b6cb); }
 let mut pc: u32 = 0x46b6cb;
 loop { match pc {
 0x46b6cb => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x46b82b; continue; }
  pc = 0x46b6e6; continue;
 }
 0x46b6e6 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.ebx); }
  if !cpu.zf { pc = 0x46b6f4; continue; }
  pc = 0x46b6ed; continue;
 }
 0x46b6ed => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x46b875; continue;
 }
 0x46b6f4 => {
  { cpu.sub32(cpu.r32(0x48a6e0u32), cpu.ebx); }
  if !cpu.zf { pc = 0x46b729; continue; }
  pc = 0x46b6fc; continue;
 }
 0x46b6fc => {
  { cpu.sub32(cpu.edx, cpu.ebx); }
  if (cpu.cf || cpu.zf) { pc = 0x46b722; continue; }
  pc = 0x46b700; continue;
 }
 0x46b700 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  pc = 0x46b703; continue;
 }
 0x46b703 => {
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.ecx)), 0xffu16); }
  if (!cpu.cf && !cpu.zf) { pc = 0x46b867; continue; }
  pc = 0x46b70e; continue;
 }
 0x46b70e => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.and16((cpu.eax as u16), (cpu.eax as u16)); }
  if cpu.zf { pc = 0x46b722; continue; }
  pc = 0x46b71d; continue;
 }
 0x46b71d => {
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.edx); }
  if cpu.cf { pc = 0x46b703; continue; }
  pc = 0x46b722; continue;
 }
 0x46b722 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x46b875; continue;
 }
 0x46b729 => {
  { cpu.sub32(cpu.r32(0x482accu32), 0x1u32); }
  if !cpu.zf { pc = 0x46b782; continue; }
  pc = 0x46b732; continue;
 }
 0x46b732 => {
  { cpu.sub32(cpu.edx, cpu.ebx); }
  if (cpu.cf || cpu.zf) { pc = 0x46b746; continue; }
  pc = 0x46b736; continue;
 }
 0x46b736 => {
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x46b73f); f_0046b87a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  pc = 0x46b746; continue;
 }
 0x46b746 => {
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x220u32; cpu.push(v); }
  { let v = cpu.r32(0x48a6f0u32); cpu.push(v); }
  let t = cpu.r32(0x479154u32); cpu.push(0x46b762); cpu.call(t);
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x46b867; continue; }
  pc = 0x46b76a; continue;
 }
 0x46b76a => {
  { cpu.sub32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)), cpu.ebx); }
  if !cpu.zf { pc = 0x46b867; continue; }
  pc = 0x46b773; continue;
 }
 0x46b773 => {
  { cpu.sub8(cpu.r8(0xffffffffu32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x46b875; continue; }
  pc = 0x46b77d; continue;
 }
 0x46b77d => {
  pc = 0x46b864; continue;
 }
 0x46b782 => {
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x479154u32); cpu.edi = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x220u32; cpu.push(v); }
  { let v = cpu.r32(0x48a6f0u32); cpu.push(v); }
  let t = cpu.edi; cpu.push(0x46b7a1); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x46b7b8; continue; }
  pc = 0x46b7a7; continue;
 }
 0x46b7a7 => {
  { cpu.sub32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)), cpu.ebx); }
  if !cpu.zf { pc = 0x46b867; continue; }
  pc = 0x46b7b0; continue;
 }
 0x46b7b0 => {
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.esi); cpu.eax = v; }
  pc = 0x46b875; continue;
 }
 0x46b7b8 => {
  { cpu.sub32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)), cpu.ebx); }
  if !cpu.zf { pc = 0x46b867; continue; }
  pc = 0x46b7c1; continue;
 }
 0x46b7c1 => {
  let t = cpu.r32(0x479070u32); cpu.push(0x46b7c7); cpu.call(t);
  { cpu.sub32(cpu.eax, 0x7au32); }
  if !cpu.zf { pc = 0x46b867; continue; }
  pc = 0x46b7d0; continue;
 }
 0x46b7d0 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x10u32.wrapping_add(cpu.ebp))); }
  if !cpu.cf { pc = 0x46b827; continue; }
  pc = 0x46b7d5; continue;
 }
 0x46b7d5 => {
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0x482accu32); cpu.push(v); }
  { let v: u32 = 0xfffffffeu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0x48a6f0u32); cpu.push(v); }
  let t = cpu.edi; cpu.push(0x46b7f2); cpu.call(t);
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x46b867; continue; }
  pc = 0x46b7f9; continue;
 }
 0x46b7f9 => {
  { cpu.sub32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)), cpu.ebx); }
  if !cpu.zf { pc = 0x46b867; continue; }
  pc = 0x46b7fe; continue;
 }
 0x46b7fe => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x10u32.wrapping_add(cpu.ebp))); }
  if (!cpu.cf && !cpu.zf) { pc = 0x46b827; continue; }
  pc = 0x46b806; continue;
 }
 0x46b806 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x46b821; continue; }
  pc = 0x46b80c; continue;
 }
 0x46b80c => {
  { let v: u8 = cpu.r8(0xfffffffeu32.wrapping_add(cpu.ebp).wrapping_add(cpu.edx.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub8((cpu.ecx as u8), (cpu.ebx as u8)); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  if cpu.zf { pc = 0x46b827; continue; }
  pc = 0x46b81a; continue;
 }
 0x46b81a => {
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.edx, cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); }
  if (cpu.sf != cpu.of) { pc = 0x46b80c; continue; }
  pc = 0x46b821; continue;
 }
 0x46b821 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)).wrapping_add(0x2u32); cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x46b7d0; continue;
 }
 0x46b827 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x46b875; continue;
 }
 0x46b82b => {
  { cpu.sub32(cpu.r32(0x48a6e0u32), cpu.ebx); }
  if !cpu.zf { pc = 0x46b83e; continue; }
  pc = 0x46b833; continue;
 }
 0x46b833 => {
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x46b83b); f_00470d50(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x46b875; continue;
 }
 0x46b83e => {
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x220u32; cpu.push(v); }
  { let v = cpu.r32(0x48a6f0u32); cpu.push(v); }
  let t = cpu.r32(0x479154u32); cpu.push(0x46b85b); cpu.call(t);
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x46b867; continue; }
  pc = 0x46b85f; continue;
 }
 0x46b85f => {
  { cpu.sub32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)), cpu.ebx); }
  if !cpu.zf { pc = 0x46b867; continue; }
  pc = 0x46b864; continue;
 }
 0x46b864 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  pc = 0x46b875; continue;
 }
 0x46b867 => {
  cpu.push(0x46b86c); f_0046a481(cpu);
  { let v: u32 = 0x2au32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x46b875; continue;
 }
 0x46b875 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b87a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b87a); }
 let mut pc: u32 = 0x46b87a;
 loop { match pc {
 0x46b87a => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { cpu.sub32(cpu.ecx, cpu.edx); }
  if cpu.zf { pc = 0x46b8a4; continue; }
  pc = 0x46b889; continue;
 }
 0x46b889 => {
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.eax)), (cpu.edx as u16)); }
  if cpu.zf { pc = 0x46b893; continue; }
  pc = 0x46b88e; continue;
 }
 0x46b88e => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { pc = 0x46b889; continue; }
  pc = 0x46b893; continue;
 }
 0x46b893 => {
  { cpu.sub32(cpu.ecx, cpu.edx); }
  if cpu.zf { pc = 0x46b8a4; continue; }
  pc = 0x46b897; continue;
 }
 0x46b897 => {
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.eax)), (cpu.edx as u16)); }
  if !cpu.zf { pc = 0x46b8a4; continue; }
  pc = 0x46b89c; continue;
 }
 0x46b89c => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.r32(0x8u32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46b8a4 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b8ba(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b8ba); }
 let mut pc: u32 = 0x46b8ba;
 loop { match pc {
 0x46b8ba => {
  { let v: u32 = 0x482390u32; cpu.edx = v; }
  pc = 0x470d70; continue;
 }
 0x470d70 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffd30u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  {  }
  { let v = cpu.fpu_control; cpu.w16(0xffffff5cu32.wrapping_add(cpu.ebp), v); }
  {  }
  { cpu.sub32(cpu.r32(0x48316cu32), 0x0u32); }
  if cpu.zf { pc = 0x470d9f; continue; }
  pc = 0x470d8b; continue;
 }
 0x470d8b => {
  cpu.push(0x470d90); f_0046f847(cpu);
  { let v: u8 = cpu.or8(cpu.r8(0xfffffd38u32.wrapping_add(cpu.ebp)), 0x3u8); cpu.w8(0xfffffd38u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x470d9c); f_00470e3a(cpu);
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x470d9f => {
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0); cpu.wf64(0xffffff7au32.wrapping_add(cpu.ebp), v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0); cpu.wf64(0xffffff82u32.wrapping_add(cpu.ebp), v); }
  pc = 0x470d8b; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b8c4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b8c4); }
 let mut pc: u32 = 0x46b8c4;
 loop { match pc {
 0x46b8c4 => {
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  pc = 0x46b8c6; continue;
 }
 0x46b8c6 => {
  { cpu.sub32(cpu.r32(0x48a620u32), 0x1u32); }
  if cpu.zf { pc = 0x46b8d3; continue; }
  pc = 0x46b8cf; continue;
 }
 0x46b8cf => {
  { cpu.fprem(); }
  pc = 0x46b8d8; continue;
 }
 0x46b8d3 => {
  cpu.push(0x46b8d8); f_004719ec(cpu);
  pc = 0x46b8d8; continue;
 }
 0x46b8d8 => {
  {  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  {  }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if cpu.pf() { pc = 0x46b8c6; continue; }
  pc = 0x46b8df; continue;
 }
 0x46b8df => {
  { let v = cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b8e4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b8e4); }
 let mut pc: u32 = 0x46b8e4;
 loop { match pc {
 0x46b8e4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff4u32); cpu.esp = v; }
  {  }
  { let v = cpu.fpu_control; cpu.w16(0xfffffffeu32.wrapping_add(cpu.ebp), v); }
  {  }
  { let v: u16 = cpu.r16(0xfffffffeu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u8 = cpu.or8(((cpu.eax >> 8) as u8), 0xcu8); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.fpu_control = cpu.r16(0xfffffffcu32.wrapping_add(cpu.ebp)); }
  { let v = cpu.fi64(cpu.st(0)); cpu.w64(0xfffffff4u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { cpu.fpu_control = cpu.r16(0xfffffffeu32.wrapping_add(cpu.ebp)); }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b910(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b910); }
 let mut pc: u32 = 0x46b910;
 loop { match pc {
 0x46b910 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf64(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  cpu.push(0x46b925); f_0046b932(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b932(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b932); }
 let mut pc: u32 = 0x46b932;
 loop { match pc {
 0x46b932 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  {  }
  { let v = cpu.fpu_control; cpu.w16(0x0u32.wrapping_add(cpu.esp), v); }
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.esp)), 0x27fu16); }
  if cpu.zf { pc = 0x46b946; continue; }
  pc = 0x46b941; continue;
 }
 0x46b941 => {
  cpu.push(0x46b946); f_0046fa25(cpu);
  pc = 0x46b946; continue;
 }
 0x46b946 => {
  { let v: u32 = cpu.ecx & 0x7ff00000u32; cpu.ecx = v; }
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { cpu.sub32(cpu.ecx, 0x7ff00000u32); }
  if cpu.zf { pc = 0x46b9f9; continue; }
  pc = 0x46b95c; continue;
 }
 0x46b95c => {
  cpu.push(0x46b961); f_0046fa55(cpu);
  if cpu.zf { pc = 0x46b9f5; continue; }
  pc = 0x46b967; continue;
 }
 0x46b967 => {
  { cpu.and32(cpu.eax, 0x7ff00000u32); }
  if cpu.zf { pc = 0x46ba68; continue; }
  pc = 0x46b972; continue;
 }
 0x46b972 => {
  { let v: u8 = cpu.r8(0xfu32.wrapping_add(cpu.esp)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.and8((cpu.ecx as u8), 0x80u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  if !cpu.zf { pc = 0x46bae0; continue; }
  pc = 0x46b97f; continue;
 }
 0x46b97f => {
  { let v = cpu.st(1) * cpu.st(0).log2(); cpu.fpop(); cpu.set_st(0, v); }
  cpu.push(0x46b986); f_0046fa10(cpu);
  { cpu.sub8((cpu.ecx as u8), 0x1u8); }
  if !cpu.zf { pc = 0x46b98d; continue; }
  pc = 0x46b98b; continue;
 }
 0x46b98b => {
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  pc = 0x46b98d; continue;
 }
 0x46b98d => {
  { cpu.sub32(cpu.r32(0x48a61cu32), 0x0u32); }
  if !cpu.zf { pc = 0x46faae; continue; }
  pc = 0x46b99a; continue;
 }
 0x46b99a => {
  { let v: u32 = 0x4823e8u32; cpu.ecx = v; }
  { let v: u32 = 0x1du32; cpu.edx = v; }
  pc = 0x46faf9; continue;
 }
 0x46b9aa => {
  { cpu.sub32(cpu.r32(0x48a61cu32), 0x0u32); }
  if !cpu.zf { pc = 0x46faae; continue; }
  pc = 0x46b9b7; continue;
 }
 0x46b9b7 => {
  { let v: u32 = 0x4823e8u32; cpu.ecx = v; }
  { let v: u32 = 0x1du32; cpu.edx = v; }
  cpu.push(0x46b9c7); f_0046f9b0(cpu);
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46b9c9 => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.edx = v; }
  cpu.push(0x46b9d2); f_0046fa55(cpu);
  { cpu.and8(cpu.r8(0x16u32.wrapping_add(cpu.esp)), 0x8u8); }
  if !cpu.zf { pc = 0x46b9dc; continue; }
  pc = 0x46b9d9; continue;
 }
 0x46b9d9 => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  pc = 0x46ba0f; continue;
 }
 0x46b9dc => {
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x46b9aa; continue;
 }
 0x46b9e5 => {
  { cpu.and8(cpu.r8(0xeu32.wrapping_add(cpu.esp)), 0x8u8); }
  if !cpu.zf { pc = 0x46b9dc; continue; }
  pc = 0x46b9ec; continue;
 }
 0x46b9ec => {
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v: u32 = 0x7u32; cpu.eax = v; }
  pc = 0x46b9aa; continue;
 }
 0x46b9f5 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x46ba0f; continue;
 }
 0x46b9f9 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0xfffffu32; cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.r32(0x10u32.wrapping_add(cpu.esp))); cpu.eax = v; }
  if !cpu.zf { pc = 0x46b9c9; continue; }
  pc = 0x46ba06; continue;
 }
 0x46ba06 => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.edx = v; }
  cpu.push(0x46ba0f); f_0046fa55(cpu);
  pc = 0x46ba0f; continue;
 }
 0x46ba0f => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.eax & 0x7ff00000u32; cpu.eax = v; }
  { let v: u32 = cpu.edx & 0xfffffu32; cpu.edx = v; }
  { cpu.sub32(cpu.eax, 0x7ff00000u32); }
  if !cpu.zf { pc = 0x46ba2d; continue; }
  pc = 0x46ba27; continue;
 }
 0x46ba27 => {
  { let v: u32 = cpu.or32(cpu.edx, cpu.r32(0x8u32.wrapping_add(cpu.esp))); cpu.edx = v; }
  if !cpu.zf { pc = 0x46b9e5; continue; }
  pc = 0x46ba2d; continue;
 }
 0x46ba2d => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x46b9ec; continue; }
  pc = 0x46ba31; continue;
 }
 0x46ba31 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x74u32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf64(0x8u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  {  }
  cpu.unimplemented(0x46ba42, "Fnsave");
  cpu.push(0x46ba4a); f_00471f77(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.unimplemented(0x46ba4e, "Frstor");
  { let v = cpu.rf64(0x0u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0x74u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46faae; continue; }
  pc = 0x46ba5e; continue;
 }
 0x46ba5e => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x46b9aa; continue;
 }
 0x46ba68 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xfffffu32; cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.r32(0x8u32.wrapping_add(cpu.esp))); cpu.eax = v; }
  if !cpu.zf { pc = 0x46b972; continue; }
  pc = 0x46ba7b; continue;
 }
 0x46ba7b => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, 0x7ff00000u32); }
  if cpu.zf { pc = 0x46bac5; continue; }
  pc = 0x46ba88; continue;
 }
 0x46ba88 => {
  cpu.push(0x46ba8d); f_0046bb05(cpu);
  { let v: u8 = cpu.r8(0xfu32.wrapping_add(cpu.esp)); cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u8 = cpu.shr8(((cpu.ecx >> 8) as u8), 7u32); cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  { cpu.and32(cpu.r32(0x17u32.wrapping_add(cpu.esp)), 0x80u32); }
  if cpu.zf { pc = 0x46bab4; continue; }
  pc = 0x46ba9e; continue;
 }
 0x46ba9e => {
  { let v = cpu.rf80(0x482d90u32); cpu.fpush(v); }
  { cpu.and8(((cpu.ecx >> 8) as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x46baaa; continue; }
  pc = 0x46baa8; continue;
 }
 0x46baa8 => {
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  pc = 0x46baaa; continue;
 }
 0x46baaa => {
  { let v: u32 = 0x2u32; cpu.eax = v; }
  pc = 0x46b9aa; continue;
 }
 0x46bab4 => {
  { cpu.fpush(0.0); }
  { cpu.and8(((cpu.ecx >> 8) as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x46faae; continue; }
  pc = 0x46babe; continue;
 }
 0x46babe => {
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  pc = 0x46faae; continue;
 }
 0x46bac5 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u32 = cpu.eax & 0xfffffu32; cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.r32(0x10u32.wrapping_add(cpu.esp))); cpu.eax = v; }
  if !cpu.zf { pc = 0x46bad9; continue; }
  pc = 0x46bad2; continue;
 }
 0x46bad2 => {
  { cpu.fpush(1.0); }
  pc = 0x46faae; continue;
 }
 0x46bad9 => {
  { cpu.fpush(0.0); }
  pc = 0x46faae; continue;
 }
 0x46bae0 => {
  { let v = cpu.st(1); cpu.fpush(v); }
  cpu.push(0x46bae7); f_0046bb05(cpu);
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x46b97f; continue; }
  pc = 0x46baf1; continue;
 }
 0x46baf1 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf80(0x482ae0u32); cpu.fpush(v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x46b9aa; continue;
 }
 0x46faae => {
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.esp)), 0x27fu16); }
  if cpu.zf { pc = 0x46fab9; continue; }
  pc = 0x46fab6; continue;
 }
 0x46fab6 => {
  { cpu.fpu_control = cpu.r16(0x0u32.wrapping_add(cpu.esp)); }
  pc = 0x46fab9; continue;
 }
 0x46fab9 => {
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46faf9 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.and32(cpu.eax, 0x7ff00000u32); cpu.eax = v; }
  if cpu.zf { pc = 0x46fb4a; continue; }
  pc = 0x46fb0d; continue;
 }
 0x46fb0d => {
  { cpu.sub32(cpu.eax, 0x7ff00000u32); }
  if cpu.zf { pc = 0x46fb73; continue; }
  pc = 0x46fb14; continue;
 }
 0x46fb14 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), 0x27fu16); }
  if cpu.zf { pc = 0x46fb48; continue; }
  pc = 0x46fb1e; continue;
 }
 0x46fb1e => {
  { let v: u16 = cpu.and16((cpu.eax as u16), 0x20u16); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  if !cpu.zf { pc = 0x46fb45; continue; }
  pc = 0x46fb24; continue;
 }
 0x46fb24 => {
  {  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v: u16 = cpu.and16((cpu.eax as u16), 0x20u16); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  if cpu.zf { pc = 0x46fb45; continue; }
  pc = 0x46fb2d; continue;
 }
 0x46fb2d => {
  { let v: u32 = 0x8u32; cpu.eax = v; }
  pc = 0x46fb32; continue;
 }
 0x46fb32 => {
  { cpu.sub32(cpu.edx, 0x1du32); }
  if cpu.zf { pc = 0x46fb3e; continue; }
  pc = 0x46fb37; continue;
 }
 0x46fb37 => {
  cpu.push(0x46fb3c); f_0046f9c7(cpu);
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46fb3e => {
  cpu.push(0x46fb43); f_0046f9b0(cpu);
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46fb45 => {
  { cpu.fpu_control = cpu.r16(0x0u32.wrapping_add(cpu.esp)); }
  pc = 0x46fb48; continue;
 }
 0x46fb48 => {
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46fb4a => {
  { let v = cpu.rf64(0x47be2cu32); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { cpu.fscale(); }
  { let v = cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0).abs(); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x47be1cu32); cpu.fcom(a, b); cpu.fpop();  }
  {  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  { let v: u32 = 0x4u32; cpu.eax = v; }
  if !cpu.cf { pc = 0x46fb32; continue; }
  pc = 0x46fb6b; continue;
 }
 0x46fb6b => {
  { let v = cpu.st(0) * cpu.rf64(0x47be3cu32); cpu.set_st(0, v); }
  pc = 0x46fb32; continue;
 }
 0x46fb73 => {
  { let v = cpu.rf64(0x47be24u32); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { cpu.fscale(); }
  { let v = cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0).abs(); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x47be14u32); cpu.fcom(a, b); cpu.fpop();  }
  {  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  { let v: u32 = 0x3u32; cpu.eax = v; }
  if (cpu.cf || cpu.zf) { pc = 0x46fb32; continue; }
  pc = 0x46fb94; continue;
 }
 0x46fb94 => {
  { let v = cpu.st(0) * cpu.rf64(0x47be34u32); cpu.set_st(0, v); }
  pc = 0x46fb32; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046bb05(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46bb05); }
 let mut pc: u32 = 0x46bb05;
 loop { match pc {
 0x46bb05 => {
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.round(cpu.st(0)); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u8 = 0x0u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  {  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if !cpu.zf { pc = 0x46bb2a; continue; }
  pc = 0x46bb13; continue;
 }
 0x46bb13 => {
  { let v = cpu.st(0) * cpu.rf64(0x4823e0u32); cpu.set_st(0, v); }
  { let v: u8 = cpu.inc8((cpu.ecx as u8)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.round(cpu.st(0)); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.fcom(a, b); cpu.fpop(); cpu.fpop();  }
  {  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if !cpu.zf { pc = 0x46bb29; continue; }
  pc = 0x46bb27; continue;
 }
 0x46bb27 => {
  { let v: u8 = cpu.inc8((cpu.ecx as u8)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  pc = 0x46bb29; continue;
 }
 0x46bb29 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46bb2a => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046bb2d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46bb2d); }
 let mut pc: u32 = 0x46bb2d;
 loop { match pc {
 0x46bb2d => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x49u32; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x46bb49); f_0046d830(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46bb5c); f_0047210c(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046bb61(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46bb61); }
 let mut pc: u32 = 0x46bb61;
 loop { match pc {
 0x46bb61 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xf8u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.sub32(cpu.esi, 0x2u32); }
  if cpu.cf { pc = 0x46bcb0; continue; }
  pc = 0x46bb79; continue;
 }
 0x46bb79 => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x46bcb0; continue; }
  pc = 0x46bb83; continue;
 }
 0x46bb83 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.imul2_32(cpu.esi, cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = 0xffffff80u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xffffff08u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.ebx); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x46bba0; continue;
 }
 0x46bba0 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v = cpu.edi; cpu.div32(v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x8u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x46bbe0; continue; }
  pc = 0x46bbb1; continue;
 }
 0x46bbb1 => {
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x46bbbc); f_0046bcb5(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x46bbbf; continue;
 }
 0x46bbbf => {
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)).wrapping_sub(0x4u32); cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)).wrapping_sub(0x4u32); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if (cpu.sf != cpu.of) { pc = 0x46bcb0; continue; }
  pc = 0x46bbd4; continue;
 }
 0x46bbd4 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  pc = 0x46bba0; continue;
 }
 0x46bbe0 => {
  { let v: u32 = cpu.shr32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.imul2_32(cpu.eax, cpu.edi); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46bbef); f_0046bd03(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi.wrapping_add(cpu.esi); cpu.edi = v; }
  pc = 0x46bbf7; continue;
 }
 0x46bbf7 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  if (!cpu.cf && !cpu.zf) { pc = 0x46bc0f; continue; }
  pc = 0x46bc04; continue;
 }
 0x46bc04 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(0x46bc09); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x46bbf7; continue; }
  pc = 0x46bc0f; continue;
 }
 0x46bc0f => {
  { let v: u32 = cpu.edi.wrapping_sub(cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if (cpu.cf || cpu.zf) { pc = 0x46bc21; continue; }
  pc = 0x46bc16; continue;
 }
 0x46bc16 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(0x46bc1b); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if (cpu.sf == cpu.of) { pc = 0x46bc0f; continue; }
  pc = 0x46bc21; continue;
 }
 0x46bc21 => {
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { cpu.sub32(cpu.edi, cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); }
  { let v = cpu.edi; cpu.push(v); }
  if cpu.cf { pc = 0x46bc37; continue; }
  pc = 0x46bc2a; continue;
 }
 0x46bc2a => {
  { let v = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x46bc32); f_0046bd03(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x46bbf7; continue;
 }
 0x46bc37 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x46bc3d); f_0046bd03(cpu);
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.ebx); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.ecx, cpu.edx); }
  if (cpu.sf != cpu.of) { pc = 0x46bc80; continue; }
  pc = 0x46bc50; continue;
 }
 0x46bc50 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.ecx.wrapping_mul(1)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.edi); }
  if !cpu.cf { pc = 0x46bc71; continue; }
  pc = 0x46bc5a; continue;
 }
 0x46bc5a => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)).wrapping_add(0x4u32); cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)).wrapping_add(0x4u32); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x46bc71; continue;
 }
 0x46bc71 => {
  { cpu.sub32(cpu.eax, cpu.esi); }
  if !cpu.cf { pc = 0x46bbbf; continue; }
  pc = 0x46bc79; continue;
 }
 0x46bc79 => {
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x46bba0; continue;
 }
 0x46bc80 => {
  { cpu.sub32(cpu.eax, cpu.esi); }
  if !cpu.cf { pc = 0x46bc99; continue; }
  pc = 0x46bc84; continue;
 }
 0x46bc84 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)).wrapping_add(0x4u32); cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)).wrapping_add(0x4u32); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x46bc99; continue;
 }
 0x46bc99 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ebx); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if !cpu.cf { pc = 0x46bbbf; continue; }
  pc = 0x46bca6; continue;
 }
 0x46bca6 => {
  { let v: u32 = cpu.edi.wrapping_sub(cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  pc = 0x46bba0; continue;
 }
 0x46bcb0 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046bcb5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46bcb5); }
 let mut pc: u32 = 0x46bcb5;
 loop { match pc {
 0x46bcb5 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if (cpu.cf || cpu.zf) { pc = 0x46bd00; continue; }
  pc = 0x46bcc3; continue;
 }
 0x46bcc3 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x46bccd; continue;
 }
 0x46bccd => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  pc = 0x46bcd3; continue;
 }
 0x46bcd3 => {
  { cpu.sub32(cpu.esi, cpu.edi); }
  if (!cpu.cf && !cpu.zf) { pc = 0x46bce9; continue; }
  pc = 0x46bcd7; continue;
 }
 0x46bcd7 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(0x46bcdc); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x46bce4; continue; }
  pc = 0x46bce2; continue;
 }
 0x46bce2 => {
  { let v: u32 = cpu.esi; cpu.ebx = v; }
  pc = 0x46bce4; continue;
 }
 0x46bce4 => {
  { let v: u32 = cpu.esi.wrapping_add(cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.esi = v; }
  pc = 0x46bcd3; continue;
 }
 0x46bce9 => {
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x46bcf3); f_0046bd03(cpu);
  { let v: u32 = cpu.edi.wrapping_sub(cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x8u32.wrapping_add(cpu.ebp))); }
  if (!cpu.cf && !cpu.zf) { pc = 0x46bccd; continue; }
  pc = 0x46bcfe; continue;
 }
 0x46bcfe => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x46bd00; continue;
 }
 0x46bd00 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046bd03(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46bd03); }
 let mut pc: u32 = 0x46bd03;
 loop { match pc {
 0x46bd03 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  { let v = cpu.esi; cpu.push(v); }
  if cpu.zf { pc = 0x46bd2d; continue; }
  pc = 0x46bd10; continue;
 }
 0x46bd10 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x46bd2d; continue; }
  pc = 0x46bd1b; continue;
 }
 0x46bd1b => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x1u32.wrapping_add(cpu.edx); cpu.esi = v; }
  pc = 0x46bd1f; continue;
 }
 0x46bd1f => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  if !cpu.zf { pc = 0x46bd1f; continue; }
  pc = 0x46bd2c; continue;
 }
 0x46bd2c => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x46bd2d; continue;
 }
 0x46bd2d => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046bd2f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46bd2f); }
 let mut pc: u32 = 0x46bd2f;
 loop { match pc {
 0x46bd2f => {
  { let v = 0x19u32; cpu.push(v); }
  cpu.push(0x46bd36); f_0046c568(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046bd38(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46bd38); }
 let mut pc: u32 = 0x46bd38;
 loop { match pc {
 0x46bd38 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x46bd44); f_0046caf0(cpu);
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x46bd55); f_0046bd67(cpu);
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  cpu.push(0x46bd5f); f_0046cb42(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046bd67(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46bd67); }
 let mut pc: u32 = 0x46bd67;
 loop { match pc {
 0x46bd67 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.imul2_32(cpu.edi, cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi; cpu.ebx = v; }
  if !cpu.zf { pc = 0x46bd8b; continue; }
  pc = 0x46bd84; continue;
 }
 0x46bd84 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x46be58; continue;
 }
 0x46bd8b => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { cpu.and16(cpu.r16(0xcu32.wrapping_add(cpu.esi)), 0x10cu16); }
  if cpu.zf { pc = 0x46bd9e; continue; }
  pc = 0x46bd96; continue;
 }
 0x46bd96 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  pc = 0x46bda5; continue;
 }
 0x46bd9e => {
  { let v: u32 = 0x1000u32; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  pc = 0x46bda5; continue;
 }
 0x46bda5 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x108u32); cpu.ecx = v; }
  if cpu.zf { pc = 0x46bdd9; continue; }
  pc = 0x46bdb0; continue;
 }
 0x46bdb0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46bdd9; continue; }
  pc = 0x46bdb7; continue;
 }
 0x46bdb7 => {
  { cpu.sub32(cpu.ebx, cpu.eax); }
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  if cpu.cf { pc = 0x46bdbf; continue; }
  pc = 0x46bdbd; continue;
 }
 0x46bdbd => {
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x46bdbf; continue;
 }
 0x46bdbf => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x46bdca); f_0046d8b0(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)).wrapping_sub(cpu.edi); cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)).wrapping_add(cpu.edi); cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ebx.wrapping_sub(cpu.edi); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)).wrapping_add(cpu.edi); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x46be1f; continue;
 }
 0x46bdd9 => {
  { cpu.sub32(cpu.ebx, cpu.r32(0x14u32.wrapping_add(cpu.ebp))); }
  if cpu.cf { pc = 0x46be24; continue; }
  pc = 0x46bdde; continue;
 }
 0x46bdde => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x46bded; continue; }
  pc = 0x46bde2; continue;
 }
 0x46bde2 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x46bde8); f_0046d71b(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x46be66; continue; }
  pc = 0x46bded; continue;
 }
 0x46bded => {
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x46be00; continue; }
  pc = 0x46bdf3; continue;
 }
 0x46bdf3 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.div32(v); }
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.edx); cpu.edi = v; }
  pc = 0x46be02; continue;
 }
 0x46be00 => {
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  pc = 0x46be02; continue;
 }
 0x46be02 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x46be0e); f_0046cfca(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x46be5d; continue; }
  pc = 0x46be16; continue;
 }
 0x46be16 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)).wrapping_add(cpu.eax); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx.wrapping_sub(cpu.eax); cpu.ebx = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.cf { pc = 0x46be5d; continue; }
  pc = 0x46be1f; continue;
 }
 0x46be1f => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  pc = 0x46be4d; continue;
 }
 0x46be24 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) as i8 as i32 as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46be31); f_0047042e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x46be66; continue; }
  pc = 0x46be38; continue;
 }
 0x46be38 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x8u32.wrapping_add(cpu.ebp))); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x46be4d; continue; }
  pc = 0x46be46; continue;
 }
 0x46be46 => {
  { let v: u32 = 0x1u32; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  pc = 0x46be4d; continue;
 }
 0x46be4d => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { pc = 0x46bda5; continue; }
  pc = 0x46be55; continue;
 }
 0x46be55 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x46be58; continue;
 }
 0x46be58 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46be5d => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)) | 0x20u32; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x46be68; continue;
 }
 0x46be66 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x46be68; continue;
 }
 0x46be68 => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.div32(v); }
  pc = 0x46be58; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046be71(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46be71); }
 let mut pc: u32 = 0x46be71;
 loop { match pc {
 0x46be71 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0xffffu32; cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x4823ecu32); cpu.push(v); }
  cpu.push(0x46be89); f_004703b5(cpu);
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xeu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u16 = (cpu.eax as u16) & 0x7ff0u16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v = cpu.ecx; cpu.push(v); }
  { cpu.sub16((cpu.eax as u16), 0x7ff0u16); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  if !cpu.zf { pc = 0x46bef7; continue; }
  pc = 0x46bea2; continue;
 }
 0x46bea2 => {
  cpu.push(0x46bea7); f_0046fbc5(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x46beda; continue; }
  pc = 0x46bead; continue;
 }
 0x46bead => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x46becc; continue; }
  pc = 0x46beb2; continue;
 }
 0x46beb2 => {
  { cpu.sub32(cpu.eax, 0x3u32); }
  if !cpu.zf { pc = 0x46beda; continue; }
  pc = 0x46beb7; continue;
 }
 0x46beb7 => {
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = 0xbu32; cpu.push(v); }
  cpu.push(0x46bec7); f_0046fce0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  pc = 0x46bf3c; continue;
 }
 0x46becc => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x46bed3); f_004703b5(cpu);
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x46bf3c; continue;
 }
 0x46beda => {
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf64(0x479690u32); cpu.set_st(0, v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = 0xbu32; cpu.push(v); }
  { let v = 0x8u32; cpu.push(v); }
  pc = 0x46bf34; continue;
 }
 0x46bef7 => {
  cpu.push(0x46befc); f_00472bbd(cpu);
  { let v = cpu.st(0); cpu.wf64(0xfffffff8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf64(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if !cpu.zf { pc = 0x46bf1a; continue; }
  pc = 0x46bf0c; continue;
 }
 0x46bf0c => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x46bf13); f_004703b5(cpu);
  { let v = cpu.rf64(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x46bf3c; continue;
 }
 0x46bf1a => {
  { cpu.and8((cpu.ebx as u8), 0x20u8); }
  if !cpu.zf { pc = 0x46bf0c; continue; }
  pc = 0x46bf1f; continue;
 }
 0x46bf1f => {
  { let v = cpu.rf64(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = 0xbu32; cpu.push(v); }
  { let v = 0x10u32; cpu.push(v); }
  pc = 0x46bf34; continue;
 }
 0x46bf34 => {
  cpu.push(0x46bf39); f_0046fd34(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x1cu32); cpu.esp = v; }
  pc = 0x46bf3c; continue;
 }
 0x46bf3c => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046bf40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46bf40); }
 let mut pc: u32 = 0x46bf40;
 loop { match pc {
 0x46bf40 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0xffffu32; cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x4823f0u32); cpu.push(v); }
  cpu.push(0x46bf58); f_004703b5(cpu);
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xeu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u16 = (cpu.eax as u16) & 0x7ff0u16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v = cpu.ecx; cpu.push(v); }
  { cpu.sub16((cpu.eax as u16), 0x7ff0u16); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  if !cpu.zf { pc = 0x46bfc6; continue; }
  pc = 0x46bf71; continue;
 }
 0x46bf71 => {
  cpu.push(0x46bf76); f_0046fbc5(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x46bfa9; continue; }
  pc = 0x46bf7c; continue;
 }
 0x46bf7c => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x46bf9b; continue; }
  pc = 0x46bf81; continue;
 }
 0x46bf81 => {
  { cpu.sub32(cpu.eax, 0x3u32); }
  if !cpu.zf { pc = 0x46bfa9; continue; }
  pc = 0x46bf86; continue;
 }
 0x46bf86 => {
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x46bf96); f_0046fce0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  pc = 0x46c00b; continue;
 }
 0x46bf9b => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x46bfa2); f_004703b5(cpu);
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x46c00b; continue;
 }
 0x46bfa9 => {
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf64(0x479690u32); cpu.set_st(0, v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = 0xcu32; cpu.push(v); }
  { let v = 0x8u32; cpu.push(v); }
  pc = 0x46c003; continue;
 }
 0x46bfc6 => {
  cpu.push(0x46bfcb); f_00472bbd(cpu);
  { let v = cpu.st(0); cpu.wf64(0xfffffff8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf64(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if !cpu.zf { pc = 0x46bfe9; continue; }
  pc = 0x46bfdb; continue;
 }
 0x46bfdb => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x46bfe2); f_004703b5(cpu);
  { let v = cpu.rf64(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x46c00b; continue;
 }
 0x46bfe9 => {
  { cpu.and8((cpu.ebx as u8), 0x20u8); }
  if !cpu.zf { pc = 0x46bfdb; continue; }
  pc = 0x46bfee; continue;
 }
 0x46bfee => {
  { let v = cpu.rf64(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = 0xcu32; cpu.push(v); }
  { let v = 0x10u32; cpu.push(v); }
  pc = 0x46c003; continue;
 }
 0x46c003 => {
  cpu.push(0x46c008); f_0046fd34(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x1cu32); cpu.esp = v; }
  pc = 0x46c00b; continue;
 }
 0x46c00b => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c00f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c00f); }
 let mut pc: u32 = 0x46c00f;
 loop { match pc {
 0x46c00f => {
  { let v = cpu.r32(0x48a70cu32); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x46c01e); f_0046c021(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c021(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c021); }
 let mut pc: u32 = 0x46c021;
 loop { match pc {
 0x46c021 => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.esp)), 0xffffffe0u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x46c04a; continue; }
  pc = 0x46c028; continue;
 }
 0x46c028 => {
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x46c031); f_0046c04d(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x46c04c; continue; }
  pc = 0x46c036; continue;
 }
 0x46c036 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esp)), cpu.eax); }
  if cpu.zf { pc = 0x46c04c; continue; }
  pc = 0x46c03c; continue;
 }
 0x46c03c => {
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x46c045); f_00472bcf(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x46c028; continue; }
  pc = 0x46c04a; continue;
 }
 0x46c04a => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x46c04c; continue;
 }
 0x46c04c => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c04d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c04d); }
 let mut pc: u32 = 0x46c04d;
 loop { match pc {
 0x46c04d => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.r32(0x482dfcu32)); }
  { let v = cpu.edi; cpu.push(v); }
  if (!cpu.cf && !cpu.zf) { pc = 0x46c07c; continue; }
  pc = 0x46c05b; continue;
 }
 0x46c05b => {
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x46c062); f_0046eb88(cpu);
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x46c068); f_00472fba(cpu);
  { let v = 0x9u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  cpu.push(0x46c071); f_0046ebe9(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x46c07c; continue; }
  pc = 0x46c078; continue;
 }
 0x46c078 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x46c098; continue;
 }
 0x46c07c => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x46c083; continue; }
  pc = 0x46c080; continue;
 }
 0x46c080 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x46c083; continue;
 }
 0x46c083 => {
  { let v: u32 = cpu.esi.wrapping_add(0xfu32); cpu.esi = v; }
  { let v: u32 = cpu.and32(cpu.esi, 0xfffffff0u32); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x48ae00u32); cpu.push(v); }
  let t = cpu.r32(0x479150u32); cpu.push(0x46c098); cpu.call(t);
  pc = 0x46c098; continue;
 }
 0x46c098 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c09b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c09b); }
 let mut pc: u32 = 0x46c09b;
 loop { match pc {
 0x46c09b => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x46c0e1; continue; }
  pc = 0x46c0a4; continue;
 }
 0x46c0a4 => {
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x46c0ab); f_0046eb88(cpu);
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x46c0b1); f_00472c64(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x46c0ca; continue; }
  pc = 0x46c0b7; continue;
 }
 0x46c0b7 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46c0be); f_00472c8f(cpu);
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x46c0c5); f_0046ebe9(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46c0ca => {
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x46c0d1); f_0046ebe9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x48ae00u32); cpu.push(v); }
  let t = cpu.r32(0x47914cu32); cpu.push(0x46c0e1); cpu.call(t);
  pc = 0x46c0e1; continue;
 }
 0x46c0e1 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c0e3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c0e3); }
 let mut pc: u32 = 0x46c0e3;
 loop { match pc {
 0x46c0e3 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { pc = 0x46c0fe; continue; }
  pc = 0x46c0f0; continue;
 }
 0x46c0f0 => {
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x46c0f8); f_0046c00f(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x46c216; continue;
 }
 0x46c0fe => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x46c113; continue; }
  pc = 0x46c105; continue;
 }
 0x46c105 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x46c10b); f_0046c09b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x46c10c; continue;
 }
 0x46c10c => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x46c216; continue;
 }
 0x46c113 => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.esi, 0xffffffe0u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x46c1f7; continue; }
  pc = 0x46c11e; continue;
 }
 0x46c11e => {
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x46c125); f_0046eb88(cpu);
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x46c12b); f_00472c64(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x46c1cc; continue; }
  pc = 0x46c138; continue;
 }
 0x46c138 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x482dfcu32)); }
  if (!cpu.cf && !cpu.zf) { pc = 0x46c182; continue; }
  pc = 0x46c140; continue;
 }
 0x46c140 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46c148); f_0047346f(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46c153; continue; }
  pc = 0x46c14f; continue;
 }
 0x46c14f => {
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  pc = 0x46c17e; continue;
 }
 0x46c153 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x46c159); f_00472fba(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x46c182; continue; }
  pc = 0x46c160; continue;
 }
 0x46c160 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.cf { pc = 0x46c16a; continue; }
  pc = 0x46c168; continue;
 }
 0x46c168 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x46c16a; continue;
 }
 0x46c16a => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x46c172); f_0046d8b0(cpu);
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x46c17b); f_00472c8f(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  pc = 0x46c17e; continue;
 }
 0x46c17e => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { pc = 0x46c1c2; continue; }
  pc = 0x46c182; continue;
 }
 0x46c182 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x46c189; continue; }
  pc = 0x46c186; continue;
 }
 0x46c186 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x46c189; continue;
 }
 0x46c189 => {
  { let v: u32 = cpu.esi.wrapping_add(0xfu32); cpu.esi = v; }
  { let v: u32 = cpu.esi & 0xfffffff0u32; cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x48ae00u32); cpu.push(v); }
  let t = cpu.r32(0x479150u32); cpu.push(0x46c19e); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x46c1c2; continue; }
  pc = 0x46c1a4; continue;
 }
 0x46c1a4 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.cf { pc = 0x46c1ae; continue; }
  pc = 0x46c1ac; continue;
 }
 0x46c1ac => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x46c1ae; continue;
 }
 0x46c1ae => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x46c1b6); f_0046d8b0(cpu);
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x46c1bf); f_00472c8f(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  pc = 0x46c1c2; continue;
 }
 0x46c1c2 => {
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x46c1c9); f_0046ebe9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x46c1f3; continue;
 }
 0x46c1cc => {
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x46c1d3); f_0046ebe9(cpu);
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x46c1db; continue; }
  pc = 0x46c1d8; continue;
 }
 0x46c1d8 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x46c1db; continue;
 }
 0x46c1db => {
  { let v: u32 = cpu.esi.wrapping_add(0xfu32); cpu.esi = v; }
  { let v: u32 = cpu.esi & 0xfffffff0u32; cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x48ae00u32); cpu.push(v); }
  let t = cpu.r32(0x479148u32); cpu.push(0x46c1f1); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x46c1f3; continue;
 }
 0x46c1f3 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { pc = 0x46c214; continue; }
  pc = 0x46c1f7; continue;
 }
 0x46c1f7 => {
  { cpu.sub32(cpu.r32(0x48a70cu32), 0x0u32); }
  if cpu.zf { pc = 0x46c214; continue; }
  pc = 0x46c200; continue;
 }
 0x46c200 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x46c206); f_00472bcf(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x46c113; continue; }
  pc = 0x46c20f; continue;
 }
 0x46c20f => {
  pc = 0x46c10c; continue;
 }
 0x46c214 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x46c216; continue;
 }
 0x46c216 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c21b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c21b); }
 let mut pc: u32 = 0x46c21b;
 loop { match pc {
 0x46c21b => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x20u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x46c22c); f_0046ea13(cpu);
  { let v = 0x8u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { let v = 0x7u32; cpu.push(v); }
  { cpu.stos(4, true); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x46c23c; continue;
 }
 0x46c23c => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = 0x1u8; cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = (cpu.edx as u8) as u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.ecx & cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.eax, 3u32); cpu.eax = v; }
  { let v: u8 = cpu.shl8((cpu.ebx as u8), (cpu.ecx & 0xff)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if !cpu.zf { pc = 0x46c23c; continue; }
  pc = 0x46c257; continue;
 }
 0x46c257 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x46c264; continue; }
  pc = 0x46c25e; continue;
 }
 0x46c25e => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  pc = 0x46c264; continue;
 }
 0x46c264 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = (cpu.eax as u8) as u32; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx & cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ebx, (cpu.ecx & 0xff)); cpu.ebx = v; }
  { let v: u32 = cpu.shr32(cpu.esi, 3u32); cpu.esi = v; }
  { let v: u8 = cpu.r8(0xffffffe0u32.wrapping_add(cpu.ebp).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x46c284; continue; }
  pc = 0x46c27d; continue;
 }
 0x46c27d => {
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x46c284; continue; }
  pc = 0x46c281; continue;
 }
 0x46c281 => {
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  pc = 0x46c264; continue;
 }
 0x46c284 => {
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  pc = 0x46c286; continue;
 }
 0x46c286 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x46c2aa; continue; }
  pc = 0x46c28c; continue;
 }
 0x46c28c => {
  { let v: u32 = (cpu.eax as u8) as u32; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ecx & cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, (cpu.ecx & 0xff)); cpu.eax = v; }
  { let v: u32 = cpu.shr32(cpu.esi, 3u32); cpu.esi = v; }
  { let v: u8 = cpu.r8(0xffffffe0u32.wrapping_add(cpu.ebp).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.eax as u8)); }
  if !cpu.zf { pc = 0x46c2a6; continue; }
  pc = 0x46c2a3; continue;
 }
 0x46c2a3 => {
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  pc = 0x46c286; continue;
 }
 0x46c2a6 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)) & 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  pc = 0x46c2aa; continue;
 }
 0x46c2aa => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c2bf(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c2bf); }
 let mut pc: u32 = 0x46c2bf;
 loop { match pc {
 0x46c2bf => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), 0xau32); }
  if !cpu.zf { pc = 0x46c2d4; continue; }
  pc = 0x46c2c8; continue;
 }
 0x46c2c8 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if (cpu.sf == cpu.of) { pc = 0x46c2d4; continue; }
  pc = 0x46c2ce; continue;
 }
 0x46c2ce => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0xau32; cpu.push(v); }
  pc = 0x46c2d9; continue;
 }
 0x46c2d4 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  pc = 0x46c2d9; continue;
 }
 0x46c2d9 => {
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x46c2e4); f_0046c2ec(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c2ec(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c2ec); }
 let mut pc: u32 = 0x46c2ec;
 loop { match pc {
 0x46c2ec => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.ebp)), 0x0u32); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  if cpu.zf { pc = 0x46c306; continue; }
  pc = 0x46c2fb; continue;
 }
 0x46c2fb => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u8 = 0x2du8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.neg32(cpu.esi); cpu.esi = v; }
  pc = 0x46c309; continue;
 }
 0x46c306 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  pc = 0x46c309; continue;
 }
 0x46c309 => {
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  pc = 0x46c30b; continue;
 }
 0x46c30b => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.div32(v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.div32(v); }
  { cpu.sub32(cpu.ebx, 0x9u32); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  if (cpu.cf || cpu.zf) { pc = 0x46c327; continue; }
  pc = 0x46c322; continue;
 }
 0x46c322 => {
  { let v: u8 = (cpu.ebx as u8).wrapping_add(0x57u8); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  pc = 0x46c32a; continue;
 }
 0x46c327 => {
  { let v: u8 = (cpu.ebx as u8).wrapping_add(0x30u8); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  pc = 0x46c32a; continue;
 }
 0x46c32a => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if (!cpu.cf && !cpu.zf) { pc = 0x46c30b; continue; }
  pc = 0x46c331; continue;
 }
 0x46c331 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)) & 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  pc = 0x46c335; continue;
 }
 0x46c335 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ecx); }
  if cpu.cf { pc = 0x46c335; continue; }
  pc = 0x46c343; continue;
 }
 0x46c343 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c348(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c348); }
 let mut pc: u32 = 0x46c348;
 loop { match pc {
 0x46c348 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  pc = 0x46c350; continue;
 }
 0x46c350 => {
  { cpu.sub32(cpu.r32(0x482accu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x46c368; continue; }
  pc = 0x46c359; continue;
 }
 0x46c359 => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.edi)) as u32; cpu.eax = v; }
  { let v = 0x8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46c364); f_0046f424(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x46c377; continue;
 }
 0x46c368 => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.edi)) as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4828c0u32); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x8u32; cpu.eax = v; }
  pc = 0x46c377; continue;
 }
 0x46c377 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46c37e; continue; }
  pc = 0x46c37b; continue;
 }
 0x46c37b => {
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x46c350; continue;
 }
 0x46c37e => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.edi)) as u32; cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.esi, 0x2du32); }
  { let v: u32 = cpu.esi; cpu.ebp = v; }
  if cpu.zf { pc = 0x46c38e; continue; }
  pc = 0x46c389; continue;
 }
 0x46c389 => {
  { cpu.sub32(cpu.esi, 0x2bu32); }
  if !cpu.zf { pc = 0x46c392; continue; }
  pc = 0x46c38e; continue;
 }
 0x46c38e => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.edi)) as u32; cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x46c392; continue;
 }
 0x46c392 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x46c394; continue;
 }
 0x46c394 => {
  { cpu.sub32(cpu.r32(0x482accu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x46c3a9; continue; }
  pc = 0x46c39d; continue;
 }
 0x46c39d => {
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x46c3a5); f_0046f424(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x46c3b4; continue;
 }
 0x46c3a9 => {
  { let v: u32 = cpu.r32(0x4828c0u32); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x4u32; cpu.eax = v; }
  pc = 0x46c3b4; continue;
 }
 0x46c3b4 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46c3c5; continue; }
  pc = 0x46c3b8; continue;
 }
 0x46c3b8 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.ebx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0xffffffd0u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.ebx = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.edi)) as u32; cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x46c394; continue;
 }
 0x46c3c5 => {
  { cpu.sub32(cpu.ebp, 0x2du32); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  if !cpu.zf { pc = 0x46c3ce; continue; }
  pc = 0x46c3cc; continue;
 }
 0x46c3cc => {
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  pc = 0x46c3ce; continue;
 }
 0x46c3ce => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c3d3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c3d3); }
 let mut pc: u32 = 0x46c3d3;
 loop { match pc {
 0x46c3d3 => {
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x46c3dc); f_0046c348(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c3e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c3e0); }
 let mut pc: u32 = 0x46c3e0;
 loop { match pc {
 0x46c3e0 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x46c45a; continue; }
  pc = 0x46c3f1; continue;
 }
 0x46c3f1 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.ecx)); cpu.edx = (cpu.edx & 0xffff00ff) | ((v as u32) << 8); }
  { cpu.and8(((cpu.edx >> 8) as u8), ((cpu.edx >> 8) as u8)); }
  if cpu.zf { pc = 0x46c447; continue; }
  pc = 0x46c3f8; continue;
 }
 0x46c3f8 => {
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub8((cpu.eax as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x46c41a; continue; }
  pc = 0x46c405; continue;
 }
 0x46c405 => {
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x46c414; continue; }
  pc = 0x46c409; continue;
 }
 0x46c409 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x46c40c; continue;
 }
 0x46c40c => {
  { cpu.sub8((cpu.eax as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x46c41a; continue; }
  pc = 0x46c410; continue;
 }
 0x46c410 => {
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if !cpu.zf { pc = 0x46c409; continue; }
  pc = 0x46c414; continue;
 }
 0x46c414 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46c41a => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub8((cpu.eax as u8), ((cpu.edx >> 8) as u8)); }
  if !cpu.zf { pc = 0x46c40c; continue; }
  pc = 0x46c421; continue;
 }
 0x46c421 => {
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.esi); cpu.edi = v; }
  pc = 0x46c424; continue;
 }
 0x46c424 => {
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.ecx)); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { cpu.and8(((cpu.eax >> 8) as u8), ((cpu.eax >> 8) as u8)); }
  if cpu.zf { pc = 0x46c453; continue; }
  pc = 0x46c42b; continue;
 }
 0x46c42b => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.sub8((cpu.eax as u8), ((cpu.eax >> 8) as u8)); }
  if !cpu.zf { pc = 0x46c3f8; continue; }
  pc = 0x46c434; continue;
 }
 0x46c434 => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.ecx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x46c453; continue; }
  pc = 0x46c43b; continue;
 }
 0x46c43b => {
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u32 = cpu.ecx.wrapping_add(0x2u32); cpu.ecx = v; }
  { cpu.sub8((cpu.eax as u8), ((cpu.eax >> 8) as u8)); }
  if cpu.zf { pc = 0x46c424; continue; }
  pc = 0x46c445; continue;
 }
 0x46c445 => {
  pc = 0x46c3f8; continue;
 }
 0x46c447 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u8 = (cpu.edx as u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x4738b6; continue;
 }
 0x46c453 => {
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.edi); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46c45a => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4738a0 => {
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4738b6 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 8u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.and32(cpu.edx, 0x3u32); }
  if cpu.zf { pc = 0x4738db; continue; }
  pc = 0x4738c8; continue;
 }
 0x4738c8 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { cpu.sub8((cpu.ecx as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x4738a0; continue; }
  pc = 0x4738cf; continue;
 }
 0x4738cf => {
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x473924; continue; }
  pc = 0x4738d3; continue;
 }
 0x4738d3 => {
  { cpu.and32(cpu.edx, 0x3u32); }
  if !cpu.zf { pc = 0x4738c8; continue; }
  pc = 0x4738db; continue;
 }
 0x4738db => {
  { let v: u32 = cpu.ebx | cpu.eax; cpu.ebx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.ebx, 16u32); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ebx | cpu.eax; cpu.ebx = v; }
  pc = 0x4738e6; continue;
 }
 0x4738e6 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = 0x7efefeffu32; cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.ecx ^ cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx ^ 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x4u32); cpu.edx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x81010100u32); cpu.ecx = v; }
  if !cpu.zf { pc = 0x473928; continue; }
  pc = 0x47390c; continue;
 }
 0x47390c => {
  { let v: u32 = cpu.and32(cpu.eax, 0x81010100u32); cpu.eax = v; }
  if cpu.zf { pc = 0x4738e6; continue; }
  pc = 0x473913; continue;
 }
 0x473913 => {
  { let v: u32 = cpu.and32(cpu.eax, 0x1010100u32); cpu.eax = v; }
  if !cpu.zf { pc = 0x473922; continue; }
  pc = 0x47391a; continue;
 }
 0x47391a => {
  { let v: u32 = cpu.and32(cpu.esi, 0x80000000u32); cpu.esi = v; }
  if !cpu.zf { pc = 0x4738e6; continue; }
  pc = 0x473922; continue;
 }
 0x473922 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x473924; continue;
 }
 0x473924 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x473928 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { cpu.sub8((cpu.eax as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x473965; continue; }
  pc = 0x47392f; continue;
 }
 0x47392f => {
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x473922; continue; }
  pc = 0x473933; continue;
 }
 0x473933 => {
  { cpu.sub8(((cpu.eax >> 8) as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x47395e; continue; }
  pc = 0x473937; continue;
 }
 0x473937 => {
  { cpu.and8(((cpu.eax >> 8) as u8), ((cpu.eax >> 8) as u8)); }
  if cpu.zf { pc = 0x473922; continue; }
  pc = 0x47393b; continue;
 }
 0x47393b => {
  { let v: u32 = cpu.shr32(cpu.eax, 16u32); cpu.eax = v; }
  { cpu.sub8((cpu.eax as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x473957; continue; }
  pc = 0x473942; continue;
 }
 0x473942 => {
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x473922; continue; }
  pc = 0x473946; continue;
 }
 0x473946 => {
  { cpu.sub8(((cpu.eax >> 8) as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x473950; continue; }
  pc = 0x47394a; continue;
 }
 0x47394a => {
  { cpu.and8(((cpu.eax >> 8) as u8), ((cpu.eax >> 8) as u8)); }
  if cpu.zf { pc = 0x473922; continue; }
  pc = 0x47394e; continue;
 }
 0x47394e => {
  pc = 0x4738e6; continue;
 }
 0x473950 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x473957 => {
  { let v: u32 = 0xfffffffeu32.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x47395e => {
  { let v: u32 = 0xfffffffdu32.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x473965 => {
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c460(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c460); }
 let mut pc: u32 = 0x46c460;
 loop { match pc {
 0x46c460 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x47bcf8u32; cpu.push(v); }
  { let v = 0x46c83cu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x58u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  let t = cpu.r32(0x47913cu32); cpu.push(0x46c48c); cpu.call(t);
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u8 = ((cpu.eax >> 8) as u8); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx; cpu.w32(0x48a640u32, v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0xffu32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x48a63cu32, v); }
  { let v: u32 = cpu.shl32(cpu.ecx, 8u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.edx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x48a638u32, v); }
  { let v: u32 = cpu.shr32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x48a634u32, v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x46c4be); f_00472bea(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x46c4cb; continue; }
  pc = 0x46c4c3; continue;
 }
 0x46c4c3 => {
  { let v = 0x1cu32; cpu.push(v); }
  cpu.push(0x46c4ca); f_0046c58d(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x46c4cb; continue;
 }
 0x46c4cb => {
  cpu.push(0x46c4d0); f_0046e9ac(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x46c4dc; continue; }
  pc = 0x46c4d4; continue;
 }
 0x46c4d4 => {
  { let v = 0x10u32; cpu.push(v); }
  cpu.push(0x46c4db); f_0046c58d(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x46c4dc; continue;
 }
 0x46c4dc => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x46c4e6); f_0046d4d0(cpu);
  let t = cpu.r32(0x4790f0u32); cpu.push(0x46c4ec); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x48bf54u32, v); }
  cpu.push(0x46c4f6); f_00473e42(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x48a624u32, v); }
  cpu.push(0x46c500); f_00473bf5(cpu);
  cpu.push(0x46c505); f_00473b3c(cpu);
  cpu.push(0x46c50a); f_0046c914(cpu);
  { let v: u32 = cpu.esi; cpu.w32(0xffffffd0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xffffffa4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x479140u32); cpu.push(0x46c517); cpu.call(t);
  cpu.push(0x46c51c); f_00473ae4(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xffffff9cu32.wrapping_add(cpu.ebp), v); }
  { cpu.and8(cpu.r8(0xffffffd0u32.wrapping_add(cpu.ebp)), 0x1u8); }
  if cpu.zf { pc = 0x46c52b; continue; }
  pc = 0x46c525; continue;
 }
 0x46c525 => {
  { let v: u32 = cpu.r16(0xffffffd4u32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  pc = 0x46c52e; continue;
 }
 0x46c52b => {
  { let v = 0xau32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x46c52e; continue;
 }
 0x46c52e => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xffffff9cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x479144u32); cpu.push(0x46c53a); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46c540); f_004127f0(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xffffffa0u32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46c549); f_0046c941(cpu);
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffff98u32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x46c55a); f_0047396c(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c55d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c55d); }
 let mut pc: u32 = 0x46c55d;
 loop { match pc {
 0x46c55d => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.esp = v; }
  { let v = cpu.r32(0xffffff98u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x46c568); f_0046c952(cpu);
  f_0046c568(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c568(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c568); }
 let mut pc: u32 = 0x46c568;
 loop { match pc {
 0x46c568 => {
  { cpu.sub32(cpu.r32(0x48a62cu32), 0x1u32); }
  if !cpu.zf { pc = 0x46c576; continue; }
  pc = 0x46c571; continue;
 }
 0x46c571 => {
  cpu.push(0x46c576); f_00473f74(cpu);
  pc = 0x46c576; continue;
 }
 0x46c576 => {
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x46c57f); f_00473fad(cpu);
  { let v = 0xffu32; cpu.push(v); }
  let t = cpu.r32(0x482400u32); cpu.push(0x46c58a); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c58d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c58d); }
 let mut pc: u32 = 0x46c58d;
 loop { match pc {
 0x46c58d => {
  { cpu.sub32(cpu.r32(0x48a62cu32), 0x1u32); }
  if !cpu.zf { pc = 0x46c59b; continue; }
  pc = 0x46c596; continue;
 }
 0x46c596 => {
  cpu.push(0x46c59b); f_00473f74(cpu);
  pc = 0x46c59b; continue;
 }
 0x46c59b => {
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x46c5a4); f_00473fad(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = 0xffu32; cpu.push(v); }
  let t = cpu.r32(0x479138u32); cpu.push(0x46c5b0); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c5b1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c5b1); }
 let mut pc: u32 = 0x46c5b1;
 loop { match pc {
 0x46c5b1 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.imul2_32(cpu.edi, cpu.r32(0x14u32.wrapping_add(cpu.ebp))); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.ecx, cpu.edi); }
  if (!cpu.cf && !cpu.zf) { pc = 0x46c618; continue; }
  pc = 0x46c5cd; continue;
 }
 0x46c5cd => {
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.shr32(cpu.ebx, 1u32); cpu.ebx = v; }
  if cpu.zf { pc = 0x46c623; continue; }
  pc = 0x46c5d3; continue;
 }
 0x46c5d3 => {
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), 0x1u32); cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x46c5e1; continue; }
  pc = 0x46c5de; continue;
 }
 0x46c5de => {
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.ebx); cpu.eax = v; }
  pc = 0x46c5e1; continue;
 }
 0x46c5e1 => {
  { let v: u32 = cpu.imul2_32(cpu.eax, cpu.r32(0x14u32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(0x46c5f1); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x46c61f; continue; }
  pc = 0x46c5f7; continue;
 }
 0x46c5f7 => {
  if (cpu.sf == cpu.of) { pc = 0x46c609; continue; }
  pc = 0x46c5f9; continue;
 }
 0x46c5f9 => {
  { let v: u32 = cpu.esi.wrapping_sub(cpu.r32(0x14u32.wrapping_add(cpu.ebp))); cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), 0x0u32); }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  if !cpu.zf { pc = 0x46c611; continue; }
  pc = 0x46c604; continue;
 }
 0x46c604 => {
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.ebx); cpu.eax = v; }
  pc = 0x46c613; continue;
 }
 0x46c609 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x46c611; continue;
 }
 0x46c611 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  pc = 0x46c613; continue;
 }
 0x46c613 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), cpu.edi); }
  if (cpu.cf || cpu.zf) { pc = 0x46c5cd; continue; }
  pc = 0x46c618; continue;
 }
 0x46c618 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x46c61a; continue;
 }
 0x46c61a => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46c61f => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x46c61a; continue;
 }
 0x46c623 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46c618; continue; }
  pc = 0x46c627; continue;
 }
 0x46c627 => {
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(0x46c630); cpu.call(t);
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = !cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x46c61a; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c63d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c63d); }
 let mut pc: u32 = 0x46c63d;
 loop { match pc {
 0x46c63d => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x74u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  cpu.push(0x46c64d); f_0046cb94(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x46c690; continue; }
  pc = 0x46c655; continue;
 }
 0x46c655 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x46c65b); f_0046ea00(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)) | 0xffffffffu32; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x48u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4cu32.wrapping_add(cpu.esi), v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x46c6a8u32; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x479134u32); cpu.push(0x46c684); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x46c6a4; continue; }
  pc = 0x46c688; continue;
 }
 0x46c688 => {
  let t = cpu.r32(0x479070u32); cpu.push(0x46c68e); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x46c690; continue;
 }
 0x46c690 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x46c696); f_0046c09b(cpu);
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x46c6a2; continue; }
  pc = 0x46c69b; continue;
 }
 0x46c69b => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x46c6a1); f_0046a40e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x46c6a2; continue;
 }
 0x46c6a2 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x46c6a4; continue;
 }
 0x46c6a4 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c6a8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c6a8); }
 let mut pc: u32 = 0x46c6a8;
 loop { match pc {
 0x46c6a8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x47bd08u32; cpu.push(v); }
  { let v = 0x46c83cu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x4826f0u32); cpu.push(v); }
  let t = cpu.r32(0x47912cu32); cpu.push(0x46c6de); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x46c6ea; continue; }
  pc = 0x46c6e2; continue;
 }
 0x46c6e2 => {
  { let v = 0x10u32; cpu.push(v); }
  cpu.push(0x46c6e9); f_0046c568(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x46c6ea; continue;
 }
 0x46c6ea => {
  let t = cpu.r32(0x479130u32); cpu.push(0x46c6f0); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x4821dcu32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46c6fd; continue; }
  pc = 0x46c6fb; continue;
 }
 0x46c6fb => {
  let t = cpu.eax; cpu.push(0x46c6fd); cpu.call(t);
  pc = 0x46c6fd; continue;
 }
 0x46c6fd => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.r32(0x4cu32.wrapping_add(cpu.esi)); cpu.push(v); }
  let t = cpu.r32(0x48u32.wrapping_add(cpu.esi)); cpu.push(0x46c707); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46c70d); f_0046c744(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c725(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c725); }
 let mut pc: u32 = 0x46c725;
 loop { match pc {
 0x46c725 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x46c736); f_0047396c(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c739(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c739); }
 let mut pc: u32 = 0x46c739;
 loop { match pc {
 0x46c739 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.esp = v; }
  { let v = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x46c744); f_0046c952(cpu);
  f_0046c744(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c744(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c744); }
 let mut pc: u32 = 0x46c744;
 loop { match pc {
 0x46c744 => {
  { let v: u32 = cpu.r32(0x4821e0u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46c74f; continue; }
  pc = 0x46c74d; continue;
 }
 0x46c74d => {
  let t = cpu.eax; cpu.push(0x46c74f); cpu.call(t);
  pc = 0x46c74f; continue;
 }
 0x46c74f => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x46c755); f_0046ea13(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x46c763; continue; }
  pc = 0x46c75b; continue;
 }
 0x46c75b => {
  { let v = 0x10u32; cpu.push(v); }
  cpu.push(0x46c762); f_0046c568(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x46c763; continue;
 }
 0x46c763 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x46c769); f_0046ea7a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.push(v); }
  let t = cpu.r32(0x479128u32); cpu.push(0x46c774); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c776(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c776); }
 let mut pc: u32 = 0x46c776;
 loop { match pc {
 0x46c776 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { cpu.sub32(cpu.r32(0x48abdcu32), 0x0u32); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x46c79a; continue; }
  pc = 0x46c789; continue;
 }
 0x46c789 => {
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x46c795); f_0046a170(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  pc = 0x46c80d; continue;
 }
 0x46c79a => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x19u32; cpu.push(v); }
  cpu.push(0x46c7a2); f_0046eb88(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x46c7e7; continue; }
  pc = 0x46c7aa; continue;
 }
 0x46c7aa => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  pc = 0x46c7ad; continue;
 }
 0x46c7ad => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.eax as u8) as u32; cpu.esi = v; }
  { cpu.and8(cpu.r8(0x48ace1u32.wrapping_add(cpu.esi)), 0x4u8); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  if cpu.zf { pc = 0x46c7d1; continue; }
  pc = 0x46c7be; continue;
 }
 0x46c7be => {
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x46c7dd; continue; }
  pc = 0x46c7c4; continue;
 }
 0x46c7c4 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x46c7e3; continue; }
  pc = 0x46c7cf; continue;
 }
 0x46c7cf => {
  pc = 0x46c7d7; continue;
 }
 0x46c7d1 => {
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x46c7e7; continue; }
  pc = 0x46c7d7; continue;
 }
 0x46c7d7 => {
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x46c7ad; continue; }
  pc = 0x46c7db; continue;
 }
 0x46c7db => {
  pc = 0x46c7e7; continue;
 }
 0x46c7dd => {
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.edi)) & 0x0u8; cpu.w8(0xffffffffu32.wrapping_add(cpu.edi), v); }
  pc = 0x46c7e7; continue;
 }
 0x46c7e3 => {
  { let v: u8 = cpu.r8(0xfffffffeu32.wrapping_add(cpu.edi)) & 0x0u8; cpu.w8(0xfffffffeu32.wrapping_add(cpu.edi), v); }
  pc = 0x46c7e7; continue;
 }
 0x46c7e7 => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  if cpu.zf { pc = 0x46c802; continue; }
  pc = 0x46c7ef; continue;
 }
 0x46c7ef => {
  { let v: u32 = 0x1u32.wrapping_add(cpu.edx); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.stos(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  { cpu.stos(1, true); }
  pc = 0x46c802; continue;
 }
 0x46c802 => {
  { let v = 0x19u32; cpu.push(v); }
  cpu.push(0x46c809); f_0046ebe9(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x46c80d; continue;
 }
 0x46c80d => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c810(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c810); }
 let mut pc: u32 = 0x46c810;
 loop { match pc {
 0x46c810 => {
  cpu.push(0x46c815); f_0046ea13(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.imul2_32(cpu.ecx, 0x343fdu32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x269ec3u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.shr32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, 0x7fffu32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c83c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c83c); }
 let mut pc: u32 = 0x46c83c;
 loop { match pc {
 0x46c83c => {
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
  if !cpu.zf { pc = 0x46c8dc; continue; }
  pc = 0x46c85a; continue;
 }
 0x46c85a => {
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  pc = 0x46c86f; continue;
 }
 0x46c86f => {
  { cpu.sub32(cpu.esi, 0xffffffffu32); }
  if cpu.zf { pc = 0x46c8d5; continue; }
  pc = 0x46c874; continue;
 }
 0x46c874 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(2)); cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4))), 0x0u32); }
  if cpu.zf { pc = 0x46c8c3; continue; }
  pc = 0x46c87e; continue;
 }
 0x46c87e => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebx); cpu.ebp = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.push(0x46c887); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x46c8c3; continue; }
  pc = 0x46c890; continue;
 }
 0x46c890 => {
  if cpu.sf { pc = 0x46c8ce; continue; }
  pc = 0x46c892; continue;
 }
 0x46c892 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x46c89b); f_00469fb4(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebx); cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x46c8a8); f_00469ff6(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(2)); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  cpu.push(0x46c8b9); f_0046a08a(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebx), v); }
  let t = cpu.r32(0x8u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.push(0x46c8c3); cpu.call(t);
  pc = 0x46c8c3; continue;
 }
 0x46c8c3 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(2)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.esi = v; }
  pc = 0x46c86f; continue;
 }
 0x46c8ce => {
  { let v: u32 = 0x0u32; cpu.eax = v; }
  pc = 0x46c8f1; continue;
 }
 0x46c8d5 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x46c8f1; continue;
 }
 0x46c8dc => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebx); cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x46c8e8); f_00469ff6(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x46c8f1; continue;
 }
 0x46c8f1 => {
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
pub fn f_0046c914(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c914); }
 let mut pc: u32 = 0x46c914;
 loop { match pc {
 0x46c914 => {
  { let v: u32 = cpu.r32(0x4821d8u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46c91f; continue; }
  pc = 0x46c91d; continue;
 }
 0x46c91d => {
  let t = cpu.eax; cpu.push(0x46c91f); cpu.call(t);
  pc = 0x46c91f; continue;
 }
 0x46c91f => {
  { let v = 0x47f0d0u32; cpu.push(v); }
  { let v = 0x47f0bcu32; cpu.push(v); }
  cpu.push(0x46c92e); f_0046ca1a(cpu);
  { let v = 0x47f0b8u32; cpu.push(v); }
  { let v = 0x47f000u32; cpu.push(v); }
  cpu.push(0x46c93d); f_0046ca1a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c941(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c941); }
 let mut pc: u32 = 0x46c941;
 loop { match pc {
 0x46c941 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x46c94e); f_0046c963(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c952(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c952); }
 let mut pc: u32 = 0x46c952;
 loop { match pc {
 0x46c952 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x46c95f); f_0046c963(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c963(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c963); }
 let mut pc: u32 = 0x46c963;
 loop { match pc {
 0x46c963 => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x46c969); f_0046ca08(cpu);
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.sub32(cpu.r32(0x48a670u32), cpu.edi); }
  if !cpu.zf { pc = 0x46c985; continue; }
  pc = 0x46c974; continue;
 }
 0x46c974 => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.push(v); }
  let t = cpu.r32(0x479120u32); cpu.push(0x46c97e); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x479124u32); cpu.push(0x46c985); cpu.call(t);
  pc = 0x46c985; continue;
 }
 0x46c985 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.esp)), 0x0u32); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x48a66cu32, v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x48a668u32, v); }
  if !cpu.zf { pc = 0x46c9d9; continue; }
  pc = 0x46c99d; continue;
 }
 0x46c99d => {
  { let v: u32 = cpu.r32(0x48bf50u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46c9c8; continue; }
  pc = 0x46c9a6; continue;
 }
 0x46c9a6 => {
  { let v: u32 = cpu.r32(0x48bf4cu32); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ecx); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.cf { pc = 0x46c9c7; continue; }
  pc = 0x46c9b4; continue;
 }
 0x46c9b4 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46c9bc; continue; }
  pc = 0x46c9ba; continue;
 }
 0x46c9ba => {
  let t = cpu.eax; cpu.push(0x46c9bc); cpu.call(t);
  pc = 0x46c9bc; continue;
 }
 0x46c9bc => {
  { let v: u32 = cpu.esi.wrapping_sub(0x4u32); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.r32(0x48bf50u32)); }
  if !cpu.cf { pc = 0x46c9b4; continue; }
  pc = 0x46c9c7; continue;
 }
 0x46c9c7 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x46c9c8; continue;
 }
 0x46c9c8 => {
  { let v = 0x47f0dcu32; cpu.push(v); }
  { let v = 0x47f0d4u32; cpu.push(v); }
  cpu.push(0x46c9d7); f_0046ca1a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x46c9d9; continue;
 }
 0x46c9d9 => {
  { let v = 0x47f0e8u32; cpu.push(v); }
  { let v = 0x47f0e0u32; cpu.push(v); }
  cpu.push(0x46c9e8); f_0046ca1a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  if cpu.zf { pc = 0x46c9f6; continue; }
  pc = 0x46c9ef; continue;
 }
 0x46c9ef => {
  cpu.push(0x46c9f4); f_0046ca11(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46c9f6 => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.w32(0x48a670u32, v); }
  let t = cpu.r32(0x479138u32); cpu.push(0x46ca06); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046ca08(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46ca08); }
 let mut pc: u32 = 0x46ca08;
 loop { match pc {
 0x46ca08 => {
  { let v = 0xdu32; cpu.push(v); }
  cpu.push(0x46ca0f); f_0046eb88(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046ca11(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46ca11); }
 let mut pc: u32 = 0x46ca11;
 loop { match pc {
 0x46ca11 => {
  { let v = 0xdu32; cpu.push(v); }
  cpu.push(0x46ca18); f_0046ebe9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046ca1a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46ca1a); }
 let mut pc: u32 = 0x46ca1a;
 loop { match pc {
 0x46ca1a => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  pc = 0x46ca1f; continue;
 }
 0x46ca1f => {
  { cpu.sub32(cpu.esi, cpu.r32(0xcu32.wrapping_add(cpu.esp))); }
  if !cpu.cf { pc = 0x46ca32; continue; }
  pc = 0x46ca25; continue;
 }
 0x46ca25 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46ca2d; continue; }
  pc = 0x46ca2b; continue;
 }
 0x46ca2b => {
  let t = cpu.eax; cpu.push(0x46ca2d); cpu.call(t);
  pc = 0x46ca2d; continue;
 }
 0x46ca2d => {
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  pc = 0x46ca1f; continue;
 }
 0x46ca32 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046ca34(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46ca34); }
 let mut pc: u32 = 0x46ca34;
 loop { match pc {
 0x46ca34 => {
  { let v: u32 = cpu.r32(0x48bf40u32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x14u32; cpu.push(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  if !cpu.zf { pc = 0x46ca48; continue; }
  pc = 0x46ca41; continue;
 }
 0x46ca41 => {
  { let v: u32 = 0x200u32; cpu.eax = v; }
  pc = 0x46ca4e; continue;
 }
 0x46ca48 => {
  { cpu.sub32(cpu.eax, cpu.esi); }
  if (cpu.sf == cpu.of) { pc = 0x46ca53; continue; }
  pc = 0x46ca4c; continue;
 }
 0x46ca4c => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x46ca4e; continue;
 }
 0x46ca4e => {
  { let v: u32 = cpu.eax; cpu.w32(0x48bf40u32, v); }
  pc = 0x46ca53; continue;
 }
 0x46ca53 => {
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46ca5b); f_0046cb94(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x48af24u32, v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x46ca87; continue; }
  pc = 0x46ca66; continue;
 }
 0x46ca66 => {
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0x48bf40u32, v); }
  cpu.push(0x46ca74); f_0046cb94(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x48af24u32, v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x46ca87; continue; }
  pc = 0x46ca7f; continue;
 }
 0x46ca7f => {
  { let v = 0x1au32; cpu.push(v); }
  cpu.push(0x46ca86); f_0046c568(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x46ca87; continue;
 }
 0x46ca87 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = 0x482408u32; cpu.eax = v; }
  pc = 0x46ca8e; continue;
 }
 0x46ca8e => {
  { let v: u32 = cpu.r32(0x48af24u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(1)), v); }
  { let v: u32 = cpu.eax.wrapping_add(0x20u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, 0x482688u32); }
  if (cpu.sf != cpu.of) { pc = 0x46ca8e; continue; }
  pc = 0x46caa4; continue;
 }
 0x46caa4 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = 0x482418u32; cpu.edx = v; }
  pc = 0x46caab; continue;
 }
 0x46caab => {
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.esi, 5u32); cpu.esi = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x48ae20u32.wrapping_add(cpu.esi.wrapping_mul(4))); cpu.esi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x46cacb; continue; }
  pc = 0x46cac7; continue;
 }
 0x46cac7 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x46cace; continue; }
  pc = 0x46cacb; continue;
 }
 0x46cacb => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)) | 0xffffffffu32; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  pc = 0x46cace; continue;
 }
 0x46cace => {
  { let v: u32 = cpu.edx.wrapping_add(0x20u32); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.edx, 0x482478u32); }
  if (cpu.sf != cpu.of) { pc = 0x46caab; continue; }
  pc = 0x46cada; continue;
 }
 0x46cada => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046cadc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46cadc); }
 let mut pc: u32 = 0x46cadc;
 loop { match pc {
 0x46cadc => {
  cpu.push(0x46cae1); f_0046d777(cpu);
  { cpu.sub8(cpu.r8(0x48a668u32), 0x0u8); }
  if cpu.zf { pc = 0x46caef; continue; }
  pc = 0x46caea; continue;
 }
 0x46caea => {
  pc = 0x4744f4; continue;
 }
 0x46caef => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4744f4 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  cpu.push(0x4744ff); f_0046eb88(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = 0x3u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.sub32(cpu.r32(0x48bf40u32), cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x474568; continue; }
  pc = 0x47450b; continue;
 }
 0x47450b => {
  { let v = cpu.esi; cpu.push(v); }
  pc = 0x47450c; continue;
 }
 0x47450c => {
  { let v: u32 = cpu.r32(0x48af24u32); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 2u32); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x47455e; continue; }
  pc = 0x47451d; continue;
 }
 0x47451d => {
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.eax)), 0x83u8); }
  if cpu.zf { pc = 0x474530; continue; }
  pc = 0x474523; continue;
 }
 0x474523 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x474529); f_0046ade8(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x474530; continue; }
  pc = 0x47452f; continue;
 }
 0x47452f => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  pc = 0x474530; continue;
 }
 0x474530 => {
  { cpu.sub32(cpu.edi, 0x14u32); }
  if (cpu.sf != cpu.of) { pc = 0x47455e; continue; }
  pc = 0x474535; continue;
 }
 0x474535 => {
  { let v: u32 = cpu.r32(0x48af24u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x20u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4790c4u32); cpu.push(0x474547); cpu.call(t);
  { let v: u32 = cpu.r32(0x48af24u32); cpu.eax = v; }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.push(v); }
  cpu.push(0x474554); f_0046c09b(cpu);
  { let v: u32 = cpu.r32(0x48af24u32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1))) & 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  pc = 0x47455e; continue;
 }
 0x47455e => {
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x48bf40u32)); }
  if (cpu.sf != cpu.of) { pc = 0x47450c; continue; }
  pc = 0x474567; continue;
 }
 0x474567 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x474568; continue;
 }
 0x474568 => {
  { let v = 0x2u32; cpu.push(v); }
  cpu.push(0x47456f); f_0046ebe9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046caf0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46caf0); }
 let mut pc: u32 = 0x46caf0;
 loop { match pc {
 0x46caf0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x482408u32; cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.cf { pc = 0x46cb14; continue; }
  pc = 0x46cafd; continue;
 }
 0x46cafd => {
  { cpu.sub32(cpu.eax, 0x482668u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x46cb14; continue; }
  pc = 0x46cb04; continue;
 }
 0x46cb04 => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 5u32); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0x1cu32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46cb12); f_0046eb88(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46cb14 => {
  { let v: u32 = cpu.add32(cpu.eax, 0x20u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4790e4u32); cpu.push(0x46cb1e); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046cb1f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46cb1f); }
 let mut pc: u32 = 0x46cb1f;
 loop { match pc {
 0x46cb1f => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x14u32); }
  if (cpu.sf == cpu.of) { pc = 0x46cb33; continue; }
  pc = 0x46cb28; continue;
 }
 0x46cb28 => {
  { let v: u32 = cpu.add32(cpu.eax, 0x1cu32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46cb31); f_0046eb88(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46cb33 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0x20u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4790e4u32); cpu.push(0x46cb41); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046cb42(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46cb42); }
 let mut pc: u32 = 0x46cb42;
 loop { match pc {
 0x46cb42 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x482408u32; cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.cf { pc = 0x46cb66; continue; }
  pc = 0x46cb4f; continue;
 }
 0x46cb4f => {
  { cpu.sub32(cpu.eax, 0x482668u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x46cb66; continue; }
  pc = 0x46cb56; continue;
 }
 0x46cb56 => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 5u32); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0x1cu32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46cb64); f_0046ebe9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46cb66 => {
  { let v: u32 = cpu.add32(cpu.eax, 0x20u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4790b4u32); cpu.push(0x46cb70); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046cb71(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46cb71); }
 let mut pc: u32 = 0x46cb71;
 loop { match pc {
 0x46cb71 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x14u32); }
  if (cpu.sf == cpu.of) { pc = 0x46cb85; continue; }
  pc = 0x46cb7a; continue;
 }
 0x46cb7a => {
  { let v: u32 = cpu.add32(cpu.eax, 0x1cu32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46cb83); f_0046ebe9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46cb85 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0x20u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4790b4u32); cpu.push(0x46cb93); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046cb94(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46cb94); }
 let mut pc: u32 = 0x46cb94;
 loop { match pc {
 0x46cb94 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.imul2_32(cpu.esi, cpu.r32(0x14u32.wrapping_add(cpu.esp))); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0xffffffe0u32); }
  { let v: u32 = cpu.esi; cpu.ebx = v; }
  if (!cpu.cf && !cpu.zf) { pc = 0x46cbb4; continue; }
  pc = 0x46cba7; continue;
 }
 0x46cba7 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x46cbae; continue; }
  pc = 0x46cbab; continue;
 }
 0x46cbab => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x46cbae; continue;
 }
 0x46cbae => {
  { let v: u32 = cpu.esi.wrapping_add(0xfu32); cpu.esi = v; }
  { let v: u32 = cpu.esi & 0xfffffff0u32; cpu.esi = v; }
  pc = 0x46cbb4; continue;
 }
 0x46cbb4 => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.esi, 0xffffffe0u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x46cbf5; continue; }
  pc = 0x46cbbb; continue;
 }
 0x46cbbb => {
  { cpu.sub32(cpu.ebx, cpu.r32(0x482dfcu32)); }
  if (!cpu.cf && !cpu.zf) { pc = 0x46cbe0; continue; }
  pc = 0x46cbc3; continue;
 }
 0x46cbc3 => {
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x46cbca); f_0046eb88(cpu);
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x46cbd0); f_00472fba(cpu);
  { let v = 0x9u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  cpu.push(0x46cbd9); f_0046ebe9(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { pc = 0x46cc0b; continue; }
  pc = 0x46cbe0; continue;
 }
 0x46cbe0 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x8u32; cpu.push(v); }
  { let v = cpu.r32(0x48ae00u32); cpu.push(v); }
  let t = cpu.r32(0x479150u32); cpu.push(0x46cbef); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { pc = 0x46cc17; continue; }
  pc = 0x46cbf5; continue;
 }
 0x46cbf5 => {
  { cpu.sub32(cpu.r32(0x48a70cu32), 0x0u32); }
  if cpu.zf { pc = 0x46cc17; continue; }
  pc = 0x46cbfe; continue;
 }
 0x46cbfe => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x46cc04); f_00472bcf(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x46cc1d; continue; }
  pc = 0x46cc09; continue;
 }
 0x46cc09 => {
  pc = 0x46cbb4; continue;
 }
 0x46cc0b => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x46cc14); f_00474580(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  pc = 0x46cc17; continue;
 }
 0x46cc17 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x46cc19; continue;
 }
 0x46cc19 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46cc1d => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x46cc19; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046cc21(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46cc21); }
 let mut pc: u32 = 0x46cc21;
 loop { match pc {
 0x46cc21 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = 0x1bu32; cpu.push(v); }
  { let v: u32 = 0x47bd18u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x46cc31); f_0046eb88(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x46cc40; continue; }
  pc = 0x46cc39; continue;
 }
 0x46cc39 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x46cc3f); f_0046c09b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x46cc40; continue;
 }
 0x46cc40 => {
  { let v = 0x1bu32; cpu.push(v); }
  cpu.push(0x46cc47); f_0046ebe9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046cc4a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46cc4a); }
 let mut pc: u32 = 0x46cc4a;
 loop { match pc {
 0x46cc4a => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x46cc52); f_0046cc21(cpu);
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.esp)), 0x1u8); }
  if cpu.zf { pc = 0x46cc60; continue; }
  pc = 0x46cc59; continue;
 }
 0x46cc59 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x46cc5f); f_0046a161(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x46cc60; continue;
 }
 0x46cc60 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046cc68(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46cc68); }
 let mut pc: u32 = 0x46cc68;
 loop { match pc {
 0x46cc68 => {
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
pub fn f_0046cc87(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46cc87); }
 let mut pc: u32 = 0x46cc87;
 loop { match pc {
 0x46cc87 => {
  { cpu.sub32(cpu.r32(0x482accu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x46cc9e; continue; }
  pc = 0x46cc90; continue;
 }
 0x46cc90 => {
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x46cc9b); f_0046f424(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46cc9e => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4828c0u32); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.and32(cpu.eax, 0x4u32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046ccaf(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46ccaf); }
 let mut pc: u32 = 0x46ccaf;
 loop { match pc {
 0x46ccaf => {
  { cpu.sub32(cpu.r32(0x482accu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x46ccc9; continue; }
  pc = 0x46ccb8; continue;
 }
 0x46ccb8 => {
  { let v = 0x80u32; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x46ccc6); f_0046f424(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46ccc9 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4828c0u32); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.and32(cpu.eax, 0x80u32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046ccdc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46ccdc); }
 let mut pc: u32 = 0x46ccdc;
 loop { match pc {
 0x46ccdc => {
  { cpu.sub32(cpu.r32(0x482accu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x46ccf3; continue; }
  pc = 0x46cce5; continue;
 }
 0x46cce5 => {
  { let v = 0x8u32; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x46ccf0); f_0046f424(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46ccf3 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4828c0u32); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.and32(cpu.eax, 0x8u32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046cd04(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46cd04); }
 let mut pc: u32 = 0x46cd04;
 loop { match pc {
 0x46cd04 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x46cd17); f_0046cd1b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046cd1b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46cd1b); }
 let mut pc: u32 = 0x46cd1b;
 loop { match pc {
 0x46cd1b => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.edi); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x46cd33; continue;
 }
 0x46cd33 => {
  { cpu.sub32(cpu.r32(0x482accu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x46cd4b; continue; }
  pc = 0x46cd3c; continue;
 }
 0x46cd3c => {
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { let v = 0x8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46cd47); f_0046f424(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x46cd5a; continue;
 }
 0x46cd4b => {
  { let v: u32 = cpu.r32(0x4828c0u32); cpu.ecx = v; }
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x8u32; cpu.eax = v; }
  pc = 0x46cd5a; continue;
 }
 0x46cd5a => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46cd63; continue; }
  pc = 0x46cd5e; continue;
 }
 0x46cd5e => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x46cd33; continue;
 }
 0x46cd63 => {
  { cpu.sub8((cpu.ebx as u8), 0x2du8); }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x46cd71; continue; }
  pc = 0x46cd6b; continue;
 }
 0x46cd6b => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)) | 0x2u32; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  pc = 0x46cd76; continue;
 }
 0x46cd71 => {
  { cpu.sub8((cpu.ebx as u8), 0x2bu8); }
  if !cpu.zf { pc = 0x46cd7c; continue; }
  pc = 0x46cd76; continue;
 }
 0x46cd76 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x46cd7c; continue;
 }
 0x46cd7c => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x46cf10; continue; }
  pc = 0x46cd87; continue;
 }
 0x46cd87 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if cpu.zf { pc = 0x46cf10; continue; }
  pc = 0x46cd90; continue;
 }
 0x46cd90 => {
  { cpu.sub32(cpu.eax, 0x24u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x46cf10; continue; }
  pc = 0x46cd99; continue;
 }
 0x46cd99 => {
  { let v = 0x10u32; cpu.push(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x46cdc4; continue; }
  pc = 0x46cda0; continue;
 }
 0x46cda0 => {
  { cpu.sub8((cpu.ebx as u8), 0x30u8); }
  if cpu.zf { pc = 0x46cdae; continue; }
  pc = 0x46cda5; continue;
 }
 0x46cda5 => {
  { let v: u32 = 0xau32; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  pc = 0x46cde0; continue;
 }
 0x46cdae => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0x78u8); }
  if cpu.zf { pc = 0x46cdc1; continue; }
  pc = 0x46cdb4; continue;
 }
 0x46cdb4 => {
  { cpu.sub8((cpu.eax as u8), 0x58u8); }
  if cpu.zf { pc = 0x46cdc1; continue; }
  pc = 0x46cdb8; continue;
 }
 0x46cdb8 => {
  { let v: u32 = 0x8u32; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  pc = 0x46cde0; continue;
 }
 0x46cdc1 => {
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  pc = 0x46cdc4; continue;
 }
 0x46cdc4 => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), cpu.ecx); }
  if !cpu.zf { pc = 0x46cde0; continue; }
  pc = 0x46cdc9; continue;
 }
 0x46cdc9 => {
  { cpu.sub8((cpu.ebx as u8), 0x30u8); }
  if !cpu.zf { pc = 0x46cde0; continue; }
  pc = 0x46cdce; continue;
 }
 0x46cdce => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0x78u8); }
  if cpu.zf { pc = 0x46cdd8; continue; }
  pc = 0x46cdd4; continue;
 }
 0x46cdd4 => {
  { cpu.sub8((cpu.eax as u8), 0x58u8); }
  if !cpu.zf { pc = 0x46cde0; continue; }
  pc = 0x46cdd8; continue;
 }
 0x46cdd8 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x46cde0; continue;
 }
 0x46cde0 => {
  { let v: u32 = cpu.eax | 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.div32(v); }
  { let v: u32 = 0x103u32; cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x46cdf0; continue;
 }
 0x46cdf0 => {
  { cpu.sub32(cpu.r32(0x482accu32), 0x1u32); }
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.esi = v; }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x46ce08; continue; }
  pc = 0x46cdfc; continue;
 }
 0x46cdfc => {
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x46ce04); f_0046f424(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x46ce13; continue;
 }
 0x46ce08 => {
  { let v: u32 = cpu.r32(0x4828c0u32); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x4u32; cpu.eax = v; }
  pc = 0x46ce13; continue;
 }
 0x46ce13 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46ce1f; continue; }
  pc = 0x46ce17; continue;
 }
 0x46ce17 => {
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(0x30u32); cpu.ecx = v; }
  pc = 0x46ce51; continue;
 }
 0x46ce1f => {
  { cpu.sub32(cpu.r32(0x482accu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x46ce33; continue; }
  pc = 0x46ce28; continue;
 }
 0x46ce28 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x46ce2f); f_0046f424(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x46ce3e; continue;
 }
 0x46ce33 => {
  { let v: u32 = cpu.r32(0x4828c0u32); cpu.eax = v; }
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.eax & cpu.edi; cpu.eax = v; }
  pc = 0x46ce3e; continue;
 }
 0x46ce3e => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46ce8c; continue; }
  pc = 0x46ce42; continue;
 }
 0x46ce42 => {
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46ce4b); f_0046ac71(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(0x37u32); cpu.ecx = v; }
  pc = 0x46ce51; continue;
 }
 0x46ce51 => {
  { cpu.sub32(cpu.ecx, cpu.r32(0x10u32.wrapping_add(cpu.ebp))); }
  if !cpu.cf { pc = 0x46ce8c; continue; }
  pc = 0x46ce56; continue;
 }
 0x46ce56 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)) | 0x8u32; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.esi, cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); }
  if cpu.cf { pc = 0x46ce76; continue; }
  pc = 0x46ce62; continue;
 }
 0x46ce62 => {
  if !cpu.zf { pc = 0x46ce70; continue; }
  pc = 0x46ce64; continue;
 }
 0x46ce64 => {
  { let v: u32 = cpu.eax | 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.div32(v); }
  { cpu.sub32(cpu.ecx, cpu.edx); }
  if (cpu.cf || cpu.zf) { pc = 0x46ce76; continue; }
  pc = 0x46ce70; continue;
 }
 0x46ce70 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)) | 0x4u32; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  pc = 0x46ce7f; continue;
 }
 0x46ce76 => {
  { let v: u32 = cpu.imul2_32(cpu.esi, cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.ecx); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x46ce7f; continue;
 }
 0x46ce7f => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  pc = 0x46cdf0; continue;
 }
 0x46ce8c => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.and8((cpu.eax as u8), 0x8u8); }
  if !cpu.zf { pc = 0x46cea9; continue; }
  pc = 0x46ce99; continue;
 }
 0x46ce99 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x46cea3; continue; }
  pc = 0x46ce9d; continue;
 }
 0x46ce9d => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x46cea3; continue;
 }
 0x46cea3 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x46cef4; continue;
 }
 0x46cea9 => {
  { cpu.and8((cpu.eax as u8), 0x4u8); }
  { let v: u32 = 0x7fffffffu32; cpu.esi = v; }
  if !cpu.zf { pc = 0x46cecd; continue; }
  pc = 0x46ceb2; continue;
 }
 0x46ceb2 => {
  { cpu.and8((cpu.eax as u8), 0x1u8); }
  if !cpu.zf { pc = 0x46cef4; continue; }
  pc = 0x46ceb6; continue;
 }
 0x46ceb6 => {
  { let v: u32 = cpu.and32(cpu.eax, 0x2u32); cpu.eax = v; }
  if cpu.zf { pc = 0x46cec4; continue; }
  pc = 0x46cebb; continue;
 }
 0x46cebb => {
  { cpu.sub32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)), 0x80000000u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x46cecd; continue; }
  pc = 0x46cec4; continue;
 }
 0x46cec4 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x46cef4; continue; }
  pc = 0x46cec8; continue;
 }
 0x46cec8 => {
  { cpu.sub32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)), cpu.esi); }
  if (cpu.cf || cpu.zf) { pc = 0x46cef4; continue; }
  pc = 0x46cecd; continue;
 }
 0x46cecd => {
  cpu.push(0x46ced2); f_0046a481(cpu);
  { cpu.and8(cpu.r8(0x14u32.wrapping_add(cpu.ebp)), 0x1u8); }
  { let v: u32 = 0x22u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if cpu.zf { pc = 0x46cee4; continue; }
  pc = 0x46cede; continue;
 }
 0x46cede => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x46cef4; continue;
 }
 0x46cee4 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) & 0x2u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.neg8((cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x46cef4; continue;
 }
 0x46cef4 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x46cefd; continue; }
  pc = 0x46cef8; continue;
 }
 0x46cef8 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x46cefd; continue;
 }
 0x46cefd => {
  { cpu.and8(cpu.r8(0x14u32.wrapping_add(cpu.ebp)), 0x2u8); }
  if cpu.zf { pc = 0x46cf0b; continue; }
  pc = 0x46cf03; continue;
 }
 0x46cf03 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x46cf0b; continue;
 }
 0x46cf0b => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x46cf1b; continue;
 }
 0x46cf10 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46cf19; continue; }
  pc = 0x46cf17; continue;
 }
 0x46cf17 => {
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x46cf19; continue;
 }
 0x46cf19 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x46cf1b; continue;
 }
 0x46cf1b => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046cf20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46cf20); }
 let mut pc: u32 = 0x46cf20;
 loop { match pc {
 0x46cf20 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x20u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  pc = 0x46cf2d; continue;
 }
 0x46cf2d => {
  { cpu.sub32(cpu.r32(0x482accu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x46cf45; continue; }
  pc = 0x46cf36; continue;
 }
 0x46cf36 => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) as u32; cpu.eax = v; }
  { let v = 0x8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46cf41); f_0046f424(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x46cf54; continue;
 }
 0x46cf45 => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4828c0u32); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x8u32; cpu.eax = v; }
  pc = 0x46cf54; continue;
 }
 0x46cf54 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46cf5b; continue; }
  pc = 0x46cf58; continue;
 }
 0x46cf58 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x46cf2d; continue;
 }
 0x46cf5b => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x46cf65); f_0046d830(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46cf71); f_00474664(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x46cf82; continue; }
  pc = 0x46cf7b; continue;
 }
 0x46cf7b => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x46cf82; continue;
 }
 0x46cf82 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { cpu.and16((cpu.edx as u16), 0x240u16); }
  if cpu.zf { pc = 0x46cf95; continue; }
  pc = 0x46cf8b; continue;
 }
 0x46cf8b => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { cpu.fpush(0.0); }
  if cpu.zf { pc = 0x46cfc6; continue; }
  pc = 0x46cf91; continue;
 }
 0x46cf91 => {
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x46cfc6; continue;
 }
 0x46cf95 => {
  { cpu.and8((cpu.edx as u8), 0x81u8); }
  if cpu.zf { pc = 0x46cfba; continue; }
  pc = 0x46cf9a; continue;
 }
 0x46cf9a => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.esi)), 0x2du8); }
  { let v = cpu.rf64(0x483010u32); cpu.fpush(v); }
  if !cpu.zf { pc = 0x46cfa7; continue; }
  pc = 0x46cfa5; continue;
 }
 0x46cfa5 => {
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  pc = 0x46cfa7; continue;
 }
 0x46cfa7 => {
  { let v = cpu.st(0); cpu.wf64(0xfffffff8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  cpu.push(0x46cfaf); f_0046a481(cpu);
  { let v = cpu.rf64(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = 0x22u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x46cfc6; continue;
 }
 0x46cfba => {
  { cpu.and8(((cpu.edx >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x46cfc3; continue; }
  pc = 0x46cfbf; continue;
 }
 0x46cfbf => {
  { cpu.fpush(0.0); }
  pc = 0x46cfa7; continue;
 }
 0x46cfc3 => {
  { let v = cpu.rf64(0x10u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  pc = 0x46cfc6; continue;
 }
 0x46cfc6 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046cfca(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46cfca); }
 let mut pc: u32 = 0x46cfca;
 loop { match pc {
 0x46cfca => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.r32(0x48af20u32)); }
  if !cpu.cf { pc = 0x46d017; continue; }
  pc = 0x46cfd7; continue;
 }
 0x46cfd7 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x48ae20u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.eax = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4))), 0x1u8); }
  if cpu.zf { pc = 0x46d017; continue; }
  pc = 0x46cff2; continue;
 }
 0x46cff2 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x46cff9); f_0046ef98(cpu);
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x46d007); f_0046d02f(cpu);
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  cpu.push(0x46d00f); f_0046eff7(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46d017 => {
  cpu.push(0x46d01c); f_0046a481(cpu);
  { let v: u32 = 0x9u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x46d027); f_0046a48a(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)) & 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046d02f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46d02f); }
 let mut pc: u32 = 0x46d02f;
 loop { match pc {
 0x46d02f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x414u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), cpu.edi); }
  { let v: u32 = cpu.edi; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x46d04f; continue; }
  pc = 0x46d048; continue;
 }
 0x46d048 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x46d1b5; continue;
 }
 0x46d04f => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 5u32); cpu.eax = v; }
  { let v: u32 = 0x48ae20u32.wrapping_add(cpu.eax.wrapping_mul(4)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 2u32); cpu.esi = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))), 0x20u8); }
  if cpu.zf { pc = 0x46d07f; continue; }
  pc = 0x46d071; continue;
 }
 0x46d071 => {
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x46d07c); f_0046d45d(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x46d07f; continue;
 }
 0x46d07f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.eax)), 0x80u8); }
  if cpu.zf { pc = 0x46d14e; continue; }
  pc = 0x46d08d; continue;
 }
 0x46d08d => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), cpu.edi); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  if (cpu.cf || cpu.zf) { pc = 0x46d189; continue; }
  pc = 0x46d09f; continue;
 }
 0x46d09f => {
  { let v: u32 = 0xfffffbecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  pc = 0x46d0a5; continue;
 }
 0x46d0a5 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x10u32.wrapping_add(cpu.ebp))); }
  if !cpu.cf { pc = 0x46d0d9; continue; }
  pc = 0x46d0b0; continue;
 }
 0x46d0b0 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), 0xau8); }
  if !cpu.zf { pc = 0x46d0c4; continue; }
  pc = 0x46d0bd; continue;
 }
 0x46d0bd => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0xdu8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x46d0c4; continue;
 }
 0x46d0c4 => {
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = 0xfffffbecu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.edx); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x400u32); }
  if (cpu.sf != cpu.of) { pc = 0x46d0a5; continue; }
  pc = 0x46d0d9; continue;
 }
 0x46d0d9 => {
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
  let t = cpu.r32(0x4790d8u32); cpu.push(0x46d0fc); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46d143; continue; }
  pc = 0x46d100; continue;
 }
 0x46d100 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)).wrapping_add(cpu.eax); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if (cpu.sf != cpu.of) { pc = 0x46d115; continue; }
  pc = 0x46d10a; continue;
 }
 0x46d10a => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x10u32.wrapping_add(cpu.ebp))); }
  if cpu.cf { pc = 0x46d09f; continue; }
  pc = 0x46d115; continue;
 }
 0x46d115 => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x46d117; continue;
 }
 0x46d117 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if !cpu.zf { pc = 0x46d1b2; continue; }
  pc = 0x46d122; continue;
 }
 0x46d122 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), cpu.edi); }
  if cpu.zf { pc = 0x46d189; continue; }
  pc = 0x46d127; continue;
 }
 0x46d127 => {
  { let v = 0x5u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), cpu.esi); }
  if !cpu.zf { pc = 0x46d17b; continue; }
  pc = 0x46d12f; continue;
 }
 0x46d12f => {
  cpu.push(0x46d134); f_0046a481(cpu);
  { let v: u32 = 0x9u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x46d13f); f_0046a48a(cpu);
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x46d184; continue;
 }
 0x46d143 => {
  let t = cpu.r32(0x479070u32); cpu.push(0x46d149); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x46d115; continue;
 }
 0x46d14e => {
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(v); }
  let t = cpu.r32(0x4790d8u32); cpu.push(0x46d161); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46d170; continue; }
  pc = 0x46d165; continue;
 }
 0x46d165 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x46d117; continue;
 }
 0x46d170 => {
  let t = cpu.r32(0x479070u32); cpu.push(0x46d176); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x46d117; continue;
 }
 0x46d17b => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x46d183); f_0046a40e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x46d184; continue;
 }
 0x46d184 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x46d1b5; continue;
 }
 0x46d189 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))), 0x40u8); }
  if cpu.zf { pc = 0x46d19e; continue; }
  pc = 0x46d192; continue;
 }
 0x46d192 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x1au8); }
  if cpu.zf { pc = 0x46d048; continue; }
  pc = 0x46d19e; continue;
 }
 0x46d19e => {
  cpu.push(0x46d1a3); f_0046a481(cpu);
  { let v: u32 = 0x1cu32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x46d1ae); f_0046a48a(cpu);
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x46d184; continue;
 }
 0x46d1b2 => {
  { let v: u32 = cpu.sub32(cpu.eax, cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  pc = 0x46d1b5; continue;
 }
 0x46d1b5 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046d1ba(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46d1ba); }
 let mut pc: u32 = 0x46d1ba;
 loop { match pc {
 0x46d1ba => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.r32(0x48af20u32)); }
  if !cpu.cf { pc = 0x46d207; continue; }
  pc = 0x46d1c7; continue;
 }
 0x46d1c7 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x48ae20u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.eax = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4))), 0x1u8); }
  if cpu.zf { pc = 0x46d207; continue; }
  pc = 0x46d1e2; continue;
 }
 0x46d1e2 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x46d1e9); f_0046ef98(cpu);
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x46d1f7); f_0046d21f(cpu);
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  cpu.push(0x46d1ff); f_0046eff7(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46d207 => {
  cpu.push(0x46d20c); f_0046a481(cpu);
  { let v: u32 = 0x9u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x46d217); f_0046a48a(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)) & 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046d21f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46d21f); }
 let mut pc: u32 = 0x46d21f;
 loop { match pc {
 0x46d21f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), 0x0u32); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  if cpu.zf { pc = 0x46d3f1; continue; }
  pc = 0x46d23b; continue;
 }
 0x46d23b => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x48ae20u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = 0x48ae20u32.wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 2u32); cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), 0x2u8); }
  if !cpu.zf { pc = 0x46d3f1; continue; }
  pc = 0x46d268; continue;
 }
 0x46d268 => {
  { cpu.and8((cpu.ecx as u8), 0x48u8); }
  if cpu.zf { pc = 0x46d28a; continue; }
  pc = 0x46d26d; continue;
 }
 0x46d26d => {
  { let v: u8 = cpu.r8(0x5u32.wrapping_add(cpu.eax)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0xau8); }
  if cpu.zf { pc = 0x46d28a; continue; }
  pc = 0x46d274; continue;
 }
 0x46d274 => {
  { let v: u32 = cpu.dec32(cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebx); cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0xau8; cpu.w8(0x5u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  pc = 0x46d28a; continue;
 }
 0x46d28a => {
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.push(v); }
  let t = cpu.r32(0x4790d4u32); cpu.push(0x46d29f); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x46d2dc; continue; }
  pc = 0x46d2a3; continue;
 }
 0x46d2a3 => {
  let t = cpu.r32(0x479070u32); cpu.push(0x46d2a9); cpu.call(t);
  { let v = 0x5u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if !cpu.zf { pc = 0x46d2c4; continue; }
  pc = 0x46d2b0; continue;
 }
 0x46d2b0 => {
  cpu.push(0x46d2b5); f_0046a481(cpu);
  { let v: u32 = 0x9u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x46d2c0); f_0046a48a(cpu);
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x46d2d4; continue;
 }
 0x46d2c4 => {
  { cpu.sub32(cpu.eax, 0x6du32); }
  if cpu.zf { pc = 0x46d3f1; continue; }
  pc = 0x46d2cd; continue;
 }
 0x46d2cd => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46d2d3); f_0046a40e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x46d2d4; continue;
 }
 0x46d2d4 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x46d3f3; continue;
 }
 0x46d2dc => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)).wrapping_add(cpu.edx); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), 0x80u8); }
  if cpu.zf { pc = 0x46d3ec; continue; }
  pc = 0x46d2f4; continue;
 }
 0x46d2f4 => {
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x46d301; continue; }
  pc = 0x46d2f8; continue;
 }
 0x46d2f8 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ebx)), 0xau8); }
  if !cpu.zf { pc = 0x46d301; continue; }
  pc = 0x46d2fd; continue;
 }
 0x46d2fd => {
  { let v: u8 = (cpu.eax as u8) | 0x4u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x46d303; continue;
 }
 0x46d301 => {
  { let v: u8 = (cpu.eax as u8) & 0xfbu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x46d303; continue;
 }
 0x46d303 => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  if !cpu.cf { pc = 0x46d3e6; continue; }
  pc = 0x46d31b; continue;
 }
 0x46d31b => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0x1au8); }
  if cpu.zf { pc = 0x46d3d6; continue; }
  pc = 0x46d328; continue;
 }
 0x46d328 => {
  { cpu.sub8((cpu.eax as u8), 0xdu8); }
  if cpu.zf { pc = 0x46d337; continue; }
  pc = 0x46d32c; continue;
 }
 0x46d32c => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  pc = 0x46d3c8; continue;
 }
 0x46d337 => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), cpu.ecx); }
  if !cpu.cf { pc = 0x46d355; continue; }
  pc = 0x46d33d; continue;
 }
 0x46d33d => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0xau8); }
  if !cpu.zf { pc = 0x46d34c; continue; }
  pc = 0x46d346; continue;
 }
 0x46d346 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)).wrapping_add(0x2u32); cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  pc = 0x46d3aa; continue;
 }
 0x46d34c => {
  { let v: u8 = 0xdu8; cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  pc = 0x46d3c8; continue;
 }
 0x46d355 => {
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.push(v); }
  let t = cpu.r32(0x4790d4u32); cpu.push(0x46d36f); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x46d37d; continue; }
  pc = 0x46d373; continue;
 }
 0x46d373 => {
  let t = cpu.r32(0x479070u32); cpu.push(0x46d379); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x46d3c4; continue; }
  pc = 0x46d37d; continue;
 }
 0x46d37d => {
  { cpu.sub32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x46d3c4; continue; }
  pc = 0x46d383; continue;
 }
 0x46d383 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))), 0x48u8); }
  if cpu.zf { pc = 0x46d39f; continue; }
  pc = 0x46d38c; continue;
 }
 0x46d38c => {
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0xau8); }
  if cpu.zf { pc = 0x46d3aa; continue; }
  pc = 0x46d393; continue;
 }
 0x46d393 => {
  { let v: u8 = 0xdu8; cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x5u32.wrapping_add(cpu.ecx).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  pc = 0x46d3c8; continue;
 }
 0x46d39f => {
  { cpu.sub32(cpu.ebx, cpu.r32(0xcu32.wrapping_add(cpu.ebp))); }
  if !cpu.zf { pc = 0x46d3af; continue; }
  pc = 0x46d3a4; continue;
 }
 0x46d3a4 => {
  { cpu.sub8(cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)), 0xau8); }
  if !cpu.zf { pc = 0x46d3af; continue; }
  pc = 0x46d3aa; continue;
 }
 0x46d3aa => {
  { let v: u8 = 0xau8; cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x46d3c7; continue;
 }
 0x46d3af => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x46d3bb); f_0046d45d(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub8(cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)), 0xau8); }
  if cpu.zf { pc = 0x46d3c8; continue; }
  pc = 0x46d3c4; continue;
 }
 0x46d3c4 => {
  { let v: u8 = 0xdu8; cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x46d3c7; continue;
 }
 0x46d3c7 => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  pc = 0x46d3c8; continue;
 }
 0x46d3c8 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), cpu.ecx); }
  if cpu.cf { pc = 0x46d31b; continue; }
  pc = 0x46d3d4; continue;
 }
 0x46d3d4 => {
  pc = 0x46d3e6; continue;
 }
 0x46d3d6 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.esi = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), 0x40u8); }
  if !cpu.zf { pc = 0x46d3e6; continue; }
  pc = 0x46d3e2; continue;
 }
 0x46d3e2 => {
  { let v: u8 = (cpu.eax as u8) | 0x2u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x46d3e6; continue;
 }
 0x46d3e6 => {
  { let v: u32 = cpu.sub32(cpu.ebx, cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x46d3ec; continue;
 }
 0x46d3ec => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x46d3f3; continue;
 }
 0x46d3f1 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x46d3f3; continue;
 }
 0x46d3f3 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046d3f8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46d3f8); }
 let mut pc: u32 = 0x46d3f8;
 loop { match pc {
 0x46d3f8 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.r32(0x48af20u32)); }
  if !cpu.cf { pc = 0x46d445; continue; }
  pc = 0x46d405; continue;
 }
 0x46d405 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x48ae20u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.eax = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4))), 0x1u8); }
  if cpu.zf { pc = 0x46d445; continue; }
  pc = 0x46d420; continue;
 }
 0x46d420 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x46d427); f_0046ef98(cpu);
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x46d435); f_0046d45d(cpu);
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  cpu.push(0x46d43d); f_0046eff7(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46d445 => {
  cpu.push(0x46d44a); f_0046a481(cpu);
  { let v: u32 = 0x9u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x46d455); f_0046a48a(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)) & 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046d45d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46d45d); }
 let mut pc: u32 = 0x46d45d;
 loop { match pc {
 0x46d45d => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x46d469); f_0046ef56(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x46d47c; continue; }
  pc = 0x46d46f; continue;
 }
 0x46d46f => {
  cpu.push(0x46d474); f_0046a481(cpu);
  { let v: u32 = 0x9u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x46d4a9; continue;
 }
 0x46d47c => {
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4790d0u32); cpu.push(0x46d48d); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.sub32(cpu.edi, 0xffffffffu32); }
  if !cpu.zf { pc = 0x46d49c; continue; }
  pc = 0x46d494; continue;
 }
 0x46d494 => {
  let t = cpu.r32(0x479070u32); cpu.push(0x46d49a); cpu.call(t);
  pc = 0x46d49e; continue;
 }
 0x46d49c => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x46d49e; continue;
 }
 0x46d49e => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46d4ae; continue; }
  pc = 0x46d4a2; continue;
 }
 0x46d4a2 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46d4a8); f_0046a40e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x46d4a9; continue;
 }
 0x46d4a9 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x46d4cd; continue;
 }
 0x46d4ae => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.esi & 0x1fu32; cpu.esi = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x48ae20u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.eax = v; }
  { let v: u8 = cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4))), 0xfdu8); cpu.w8(0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x46d4cd; continue;
 }
 0x46d4cd => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046d4d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46d4d0); }
 let mut pc: u32 = 0x46d4d0;
 loop { match pc {
 0x46d4d0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x48u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x480u32; cpu.push(v); }
  cpu.push(0x46d4e3); f_0046c00f(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x46d4f2; continue; }
  pc = 0x46d4ea; continue;
 }
 0x46d4ea => {
  { let v = 0x1bu32; cpu.push(v); }
  cpu.push(0x46d4f1); f_0046c568(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x46d4f2; continue;
 }
 0x46d4f2 => {
  { let v: u32 = cpu.esi; cpu.w32(0x48ae20u32, v); }
  { let v: u32 = 0x20u32; cpu.w32(0x48af20u32, v); }
  { let v: u32 = 0x480u32.wrapping_add(cpu.esi); cpu.eax = v; }
  pc = 0x46d508; continue;
 }
 0x46d508 => {
  { cpu.sub32(cpu.esi, cpu.eax); }
  if !cpu.cf { pc = 0x46d52a; continue; }
  pc = 0x46d50c; continue;
 }
 0x46d50c => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.esi)) & 0x0u8; cpu.w8(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) | 0xffffffffu32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)) & 0x0u32; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = 0xau8; cpu.w8(0x5u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x48ae20u32); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x24u32); cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x480u32); cpu.eax = v; }
  pc = 0x46d508; continue;
 }
 0x46d52a => {
  { let v: u32 = 0xffffffb8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x479140u32); cpu.push(0x46d534); cpu.call(t);
  { cpu.sub16(cpu.r16(0xffffffeau32.wrapping_add(cpu.ebp)), 0x0u16); }
  if cpu.zf { pc = 0x46d610; continue; }
  pc = 0x46d53f; continue;
 }
 0x46d53f => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46d610; continue; }
  pc = 0x46d54a; continue;
 }
 0x46d54a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax); cpu.ebx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edi.wrapping_mul(1)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x800u32; cpu.eax = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x46d560; continue; }
  pc = 0x46d55e; continue;
 }
 0x46d55e => {
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x46d560; continue;
 }
 0x46d560 => {
  { cpu.sub32(cpu.r32(0x48af20u32), cpu.edi); }
  if (cpu.sf == cpu.of) { pc = 0x46d5be; continue; }
  pc = 0x46d568; continue;
 }
 0x46d568 => {
  { let v: u32 = 0x48ae24u32; cpu.esi = v; }
  pc = 0x46d56d; continue;
 }
 0x46d56d => {
  { let v = 0x480u32; cpu.push(v); }
  cpu.push(0x46d577); f_0046c00f(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x46d5b8; continue; }
  pc = 0x46d57c; continue;
 }
 0x46d57c => {
  { let v: u32 = cpu.r32(0x48af20u32).wrapping_add(0x20u32); cpu.w32(0x48af20u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x480u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  pc = 0x46d58b; continue;
 }
 0x46d58b => {
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.cf { pc = 0x46d5ab; continue; }
  pc = 0x46d58f; continue;
 }
 0x46d58f => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.eax)) & 0x0u8; cpu.w8(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)) | 0xffffffffu32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)) & 0x0u32; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = 0xau8; cpu.w8(0x5u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x24u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x480u32); cpu.ecx = v; }
  pc = 0x46d58b; continue;
 }
 0x46d5ab => {
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x48af20u32), cpu.edi); }
  if (cpu.sf != cpu.of) { pc = 0x46d56d; continue; }
  pc = 0x46d5b6; continue;
 }
 0x46d5b6 => {
  pc = 0x46d5be; continue;
 }
 0x46d5b8 => {
  { let v: u32 = cpu.r32(0x48af20u32); cpu.edi = v; }
  pc = 0x46d5be; continue;
 }
 0x46d5be => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x46d610; continue; }
  pc = 0x46d5c4; continue;
 }
 0x46d5c4 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0xffffffffu32); }
  if cpu.zf { pc = 0x46d606; continue; }
  pc = 0x46d5ce; continue;
 }
 0x46d5ce => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), 0x1u8); }
  if cpu.zf { pc = 0x46d606; continue; }
  pc = 0x46d5d4; continue;
 }
 0x46d5d4 => {
  { cpu.and8((cpu.eax as u8), 0x8u8); }
  if !cpu.zf { pc = 0x46d5e3; continue; }
  pc = 0x46d5d8; continue;
 }
 0x46d5d8 => {
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x479160u32); cpu.push(0x46d5df); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46d606; continue; }
  pc = 0x46d5e3; continue;
 }
 0x46d5e3 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x48ae20u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x4u32.wrapping_add(cpu.eax), v); }
  pc = 0x46d606; continue;
 }
 0x46d606 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)).wrapping_add(0x4u32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.esi, cpu.edi); }
  if (cpu.sf != cpu.of) { pc = 0x46d5c4; continue; }
  pc = 0x46d610; continue;
 }
 0x46d610 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x46d612; continue;
 }
 0x46d612 => {
  { let v: u32 = cpu.r32(0x48ae20u32); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.ebx.wrapping_mul(8)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4))), 0xffffffffu32); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.esi = v; }
  if !cpu.zf { pc = 0x46d671; continue; }
  pc = 0x46d624; continue;
 }
 0x46d624 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v: u8 = 0x81u8; cpu.w8(0x4u32.wrapping_add(cpu.esi), v); }
  if !cpu.zf { pc = 0x46d631; continue; }
  pc = 0x46d62c; continue;
 }
 0x46d62c => {
  { let v = 0xfffffff6u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x46d63b; continue;
 }
 0x46d631 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0xfffffff5u32); cpu.eax = v; }
  pc = 0x46d63b; continue;
 }
 0x46d63b => {
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x479118u32); cpu.push(0x46d642); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.sub32(cpu.edi, 0xffffffffu32); }
  if cpu.zf { pc = 0x46d660; continue; }
  pc = 0x46d649; continue;
 }
 0x46d649 => {
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0x479160u32); cpu.push(0x46d650); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46d660; continue; }
  pc = 0x46d654; continue;
 }
 0x46d654 => {
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x46d666; continue; }
  pc = 0x46d660; continue;
 }
 0x46d660 => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.esi)) | 0x40u8; cpu.w8(0x4u32.wrapping_add(cpu.esi), v); }
  pc = 0x46d675; continue;
 }
 0x46d666 => {
  { cpu.sub32(cpu.eax, 0x3u32); }
  if !cpu.zf { pc = 0x46d675; continue; }
  pc = 0x46d66b; continue;
 }
 0x46d66b => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.esi)) | 0x8u8; cpu.w8(0x4u32.wrapping_add(cpu.esi), v); }
  pc = 0x46d675; continue;
 }
 0x46d671 => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.esi)) | 0x80u8; cpu.w8(0x4u32.wrapping_add(cpu.esi), v); }
  pc = 0x46d675; continue;
 }
 0x46d675 => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0x3u32); }
  if (cpu.sf != cpu.of) { pc = 0x46d612; continue; }
  pc = 0x46d67b; continue;
 }
 0x46d67b => {
  { let v = cpu.r32(0x48af20u32); cpu.push(v); }
  let t = cpu.r32(0x47911cu32); cpu.push(0x46d687); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046d68c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46d68c); }
 let mut pc: u32 = 0x46d68c;
 loop { match pc {
 0x46d68c => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.eax = v; }
  { let v: u32 = 0x8000u32; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x48ae20u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x80u32; cpu.eax = v; }
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.esp)), cpu.esi); }
  if !cpu.zf { pc = 0x46d6c2; continue; }
  pc = 0x46d6bd; continue;
 }
 0x46d6bd => {
  { let v: u8 = (cpu.ecx as u8) & 0x7fu8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  pc = 0x46d6cf; continue;
 }
 0x46d6c2 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.esp)), 0x4000u32); }
  if !cpu.zf { pc = 0x46d6dd; continue; }
  pc = 0x46d6cc; continue;
 }
 0x46d6cc => {
  { let v: u8 = (cpu.ecx as u8) | 0x80u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  pc = 0x46d6cf; continue;
 }
 0x46d6cf => {
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u16 = (cpu.eax as u16) & 0xc000u16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.add32(cpu.eax, cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46d6dd => {
  cpu.push(0x46d6e2); f_0046a481(cpu);
  { let v: u32 = 0x16u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046d6ed(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46d6ed); }
 let mut pc: u32 = 0x46d6ed;
 loop { match pc {
 0x46d6ed => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x46d6f8); f_0046d71b(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x46d702; continue; }
  pc = 0x46d6fd; continue;
 }
 0x46d6fd => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46d702 => {
  { cpu.and8(cpu.r8(0xdu32.wrapping_add(cpu.esi)), 0x40u8); }
  if cpu.zf { pc = 0x46d717; continue; }
  pc = 0x46d708; continue;
 }
 0x46d708 => {
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x46d710); f_004746e3(cpu);
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46d717 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046d71b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46d71b); }
 let mut pc: u32 = 0x46d71b;
 loop { match pc {
 0x46d71b => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.sub8((cpu.ecx as u8), 0x2u8); }
  if !cpu.zf { pc = 0x46d768; continue; }
  pc = 0x46d731; continue;
 }
 0x46d731 => {
  { cpu.and16((cpu.eax as u16), 0x108u16); }
  if cpu.zf { pc = 0x46d768; continue; }
  pc = 0x46d737; continue;
 }
 0x46d737 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x46d768; continue; }
  pc = 0x46d742; continue;
 }
 0x46d742 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x46d74c); f_0046cfca(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if !cpu.zf { pc = 0x46d761; continue; }
  pc = 0x46d753; continue;
 }
 0x46d753 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and8((cpu.eax as u8), 0x80u8); }
  if cpu.zf { pc = 0x46d768; continue; }
  pc = 0x46d75a; continue;
 }
 0x46d75a => {
  { let v: u8 = (cpu.eax as u8) & 0xfdu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x46d768; continue;
 }
 0x46d761 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)) | 0x20u32; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx | 0xffffffffu32; cpu.ebx = v; }
  pc = 0x46d768; continue;
 }
 0x46d768 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.r32(0x4u32.wrapping_add(cpu.esi)), 0x0u32); cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046d777(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46d777); }
 let mut pc: u32 = 0x46d777;
 loop { match pc {
 0x46d777 => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x46d77e); f_0046d780(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046d780(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46d780); }
 let mut pc: u32 = 0x46d780;
 loop { match pc {
 0x46d780 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  cpu.push(0x46d78e); f_0046eb88(cpu);
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0x48bf40u32), cpu.esi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x46d80d; continue; }
  pc = 0x46d799; continue;
 }
 0x46d799 => {
  { let v: u32 = cpu.r32(0x48af24u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46d804; continue; }
  pc = 0x46d7a5; continue;
 }
 0x46d7a5 => {
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.eax)), 0x83u8); }
  if cpu.zf { pc = 0x46d804; continue; }
  pc = 0x46d7ab; continue;
 }
 0x46d7ab => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x46d7b2); f_0046cb1f(cpu);
  { let v: u32 = cpu.r32(0x48af24u32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and8((cpu.ecx as u8), 0x83u8); }
  if cpu.zf { pc = 0x46d7f4; continue; }
  pc = 0x46d7c4; continue;
 }
 0x46d7c4 => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.esp)), 0x1u32); }
  if !cpu.zf { pc = 0x46d7da; continue; }
  pc = 0x46d7cb; continue;
 }
 0x46d7cb => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46d7d1); f_0046d6ed(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x46d7f4; continue; }
  pc = 0x46d7d7; continue;
 }
 0x46d7d7 => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  pc = 0x46d7f4; continue;
 }
 0x46d7da => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.esp)), 0x0u32); }
  if !cpu.zf { pc = 0x46d7f4; continue; }
  pc = 0x46d7e1; continue;
 }
 0x46d7e1 => {
  { cpu.and8((cpu.ecx as u8), 0x2u8); }
  if cpu.zf { pc = 0x46d7f4; continue; }
  pc = 0x46d7e6; continue;
 }
 0x46d7e6 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46d7ec); f_0046d6ed(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x46d7f4; continue; }
  pc = 0x46d7f2; continue;
 }
 0x46d7f2 => {
  { let v: u32 = cpu.edi | cpu.eax; cpu.edi = v; }
  pc = 0x46d7f4; continue;
 }
 0x46d7f4 => {
  { let v: u32 = cpu.r32(0x48af24u32); cpu.eax = v; }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x46d802); f_0046cb71(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x46d804; continue;
 }
 0x46d804 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.r32(0x48bf40u32)); }
  if (cpu.sf != cpu.of) { pc = 0x46d799; continue; }
  pc = 0x46d80d; continue;
 }
 0x46d80d => {
  { let v = 0x2u32; cpu.push(v); }
  cpu.push(0x46d814); f_0046ebe9(cpu);
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.esp)), 0x1u32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  if cpu.zf { pc = 0x46d820; continue; }
  pc = 0x46d81e; continue;
 }
 0x46d81e => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x46d820; continue;
 }
 0x46d820 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046d830(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46d830); }
 let mut pc: u32 = 0x46d830;
 loop { match pc {
 0x46d830 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, 0x3u32); }
  if cpu.zf { pc = 0x46d850; continue; }
  pc = 0x46d83c; continue;
 }
 0x46d83c => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x46d883; continue; }
  pc = 0x46d843; continue;
 }
 0x46d843 => {
  { cpu.and32(cpu.ecx, 0x3u32); }
  if !cpu.zf { pc = 0x46d83c; continue; }
  pc = 0x46d84b; continue;
 }
 0x46d84b => {
  { let v: u32 = cpu.eax.wrapping_add(0x0u32); cpu.eax = v; }
  pc = 0x46d850; continue;
 }
 0x46d850 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = 0x7efefeffu32; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax ^ cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  { cpu.and32(cpu.eax, 0x81010100u32); }
  if cpu.zf { pc = 0x46d850; continue; }
  pc = 0x46d868; continue;
 }
 0x46d868 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x46d8a1; continue; }
  pc = 0x46d86f; continue;
 }
 0x46d86f => {
  { cpu.and8(((cpu.eax >> 8) as u8), ((cpu.eax >> 8) as u8)); }
  if cpu.zf { pc = 0x46d897; continue; }
  pc = 0x46d873; continue;
 }
 0x46d873 => {
  { cpu.and32(cpu.eax, 0xff0000u32); }
  if cpu.zf { pc = 0x46d88d; continue; }
  pc = 0x46d87a; continue;
 }
 0x46d87a => {
  { cpu.and32(cpu.eax, 0xff000000u32); }
  if cpu.zf { pc = 0x46d883; continue; }
  pc = 0x46d881; continue;
 }
 0x46d881 => {
  pc = 0x46d850; continue;
 }
 0x46d883 => {
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.ecx); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46d88d => {
  { let v: u32 = 0xfffffffeu32.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.ecx); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46d897 => {
  { let v: u32 = 0xfffffffdu32.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.ecx); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46d8a1 => {
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.ecx); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046d8b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46d8b0); }
 let mut pc: u32 = 0x46d8b0;
 loop { match pc {
 0x46d8b0 => {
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
  if (cpu.cf || cpu.zf) { pc = 0x46d8d0; continue; }
  pc = 0x46d8c8; continue;
 }
 0x46d8c8 => {
  { cpu.sub32(cpu.edi, cpu.eax); }
  if cpu.cf { pc = 0x46da48; continue; }
  pc = 0x46d8d0; continue;
 }
 0x46d8d0 => {
  { cpu.and32(cpu.edi, 0x3u32); }
  if !cpu.zf { pc = 0x46d8ec; continue; }
  pc = 0x46d8d8; continue;
 }
 0x46d8d8 => {
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx & 0x3u32; cpu.edx = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x46d90c; continue; }
  pc = 0x46d8e3; continue;
 }
 0x46d8e3 => {
  { cpu.movs(4, true); }
  pc = cpu.r32(0x46d9f8u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x46d8ec => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = 0x3u32; cpu.edx = v; }
  { let v: u32 = cpu.sub32(cpu.ecx, 0x4u32); cpu.ecx = v; }
  if cpu.cf { pc = 0x46d904; continue; }
  pc = 0x46d8f8; continue;
 }
 0x46d8f8 => {
  { let v: u32 = cpu.eax & 0x3u32; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.eax); cpu.ecx = v; }
  pc = cpu.r32(0x46d910u32.wrapping_add(cpu.eax.wrapping_mul(4))); continue;
 }
 0x46d904 => {
  pc = cpu.r32(0x46da08u32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x46d90c => {
  pc = cpu.r32(0x46d98cu32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x46d920 => {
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
  if cpu.cf { pc = 0x46d90c; continue; }
  pc = 0x46d940; continue;
 }
 0x46d940 => {
  { cpu.movs(4, true); }
  pc = cpu.r32(0x46d9f8u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x46d94c => {
  { let v: u32 = cpu.edx & cpu.ecx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x2u32); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x46d90c; continue; }
  pc = 0x46d966; continue;
 }
 0x46d966 => {
  { cpu.movs(4, true); }
  pc = cpu.r32(0x46d9f8u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x46d970 => {
  { let v: u32 = cpu.edx & cpu.ecx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x46d90c; continue; }
  pc = 0x46d980; continue;
 }
 0x46d980 => {
  { cpu.movs(4, true); }
  pc = cpu.r32(0x46d9f8u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x46d9ac => {
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe4u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x46d9b4; continue;
 }
 0x46d9b4 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x46d9bc; continue;
 }
 0x46d9bc => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffecu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x46d9c4; continue;
 }
 0x46d9c4 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x46d9cc; continue;
 }
 0x46d9cc => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x46d9d4; continue;
 }
 0x46d9d4 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x46d9dc; continue;
 }
 0x46d9dc => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.edi, cpu.eax); cpu.edi = v; }
  pc = 0x46d9ef; continue;
 }
 0x46d9ef => {
  pc = cpu.r32(0x46d9f8u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x46da08 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46da10 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46da1c => {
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
 0x46da30 => {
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
 0x46da48 => {
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.esi = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.edi.wrapping_mul(1)); cpu.edi = v; }
  { cpu.and32(cpu.edi, 0x3u32); }
  if !cpu.zf { pc = 0x46da7c; continue; }
  pc = 0x46da58; continue;
 }
 0x46da58 => {
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx & 0x3u32; cpu.edx = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x46da70; continue; }
  pc = 0x46da63; continue;
 }
 0x46da63 => {
  { cpu.df = true; }
  { cpu.movs(4, true); }
  { cpu.df = false; }
  pc = cpu.r32(0x46db90u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x46da70 => {
  { let v: u32 = cpu.neg32(cpu.ecx); cpu.ecx = v; }
  pc = cpu.r32(0x46db40u32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x46da7c => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = 0x3u32; cpu.edx = v; }
  { cpu.sub32(cpu.ecx, 0x4u32); }
  if cpu.cf { pc = 0x46da94; continue; }
  pc = 0x46da88; continue;
 }
 0x46da88 => {
  { let v: u32 = cpu.eax & 0x3u32; cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.ecx, cpu.eax); cpu.ecx = v; }
  pc = cpu.r32(0x46da98u32.wrapping_add(cpu.eax.wrapping_mul(4))); continue;
 }
 0x46da94 => {
  pc = cpu.r32(0x46db90u32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x46daa8 => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & cpu.ecx; cpu.edx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x46da70; continue; }
  pc = 0x46daba; continue;
 }
 0x46daba => {
  { cpu.df = true; }
  { cpu.movs(4, true); }
  { cpu.df = false; }
  pc = cpu.r32(0x46db90u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x46dac8 => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & cpu.ecx; cpu.edx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.esi.wrapping_sub(0x2u32); cpu.esi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(0x2u32); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x46da70; continue; }
  pc = 0x46dae4; continue;
 }
 0x46dae4 => {
  { cpu.df = true; }
  { cpu.movs(4, true); }
  { cpu.df = false; }
  pc = cpu.r32(0x46db90u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x46daf0 => {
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
  if cpu.cf { pc = 0x46da70; continue; }
  pc = 0x46db16; continue;
 }
 0x46db16 => {
  { cpu.df = true; }
  { cpu.movs(4, true); }
  { cpu.df = false; }
  pc = cpu.r32(0x46db90u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x46db44 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x46db4c; continue;
 }
 0x46db4c => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x46db54; continue;
 }
 0x46db54 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x46db5c; continue;
 }
 0x46db5c => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x46db64; continue;
 }
 0x46db64 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x46db6c; continue;
 }
 0x46db6c => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x46db74; continue;
 }
 0x46db74 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.edi, cpu.eax); cpu.edi = v; }
  pc = 0x46db87; continue;
 }
 0x46db87 => {
  pc = cpu.r32(0x46db90u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x46dba0 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46dba8 => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46dbb8 => {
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
 0x46dbcc => {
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
pub fn f_0046dbe5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46dbe5); }
 let mut pc: u32 = 0x46dbe5;
 loop { match pc {
 0x46dbe5 => {
  { let v = 0x30000u32; cpu.push(v); }
  { let v = 0x10000u32; cpu.push(v); }
  cpu.push(0x46dbf4); f_004747ab(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046dc35(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46dc35); }
 let mut pc: u32 = 0x46dc35;
 loop { match pc {
 0x46dbf7 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.sub32(cpu.esp, 0x18u32); cpu.esp = v; }
  { let v = cpu.rf64(0x47bd28u32); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf64(0xfffffff8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf64(0x47bd20u32); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf64(0xfffffff0u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf64(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(0) / cpu.rf64(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf64(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.set_st(0, v); }
  { let v = cpu.rf64(0xfffffff0u32.wrapping_add(cpu.ebp)) - cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf64(0xffffffe8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf64(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x479690u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if (cpu.cf || cpu.zf) { pc = 0x46dc31; continue; }
  pc = 0x46dc2c; continue;
 }
 0x46dc2c => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46dc31 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46dc35 => {
  { let v = 0x47bd4cu32; cpu.push(v); }
  let t = cpu.r32(0x479144u32); cpu.push(0x46dc40); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46dc59; continue; }
  pc = 0x46dc44; continue;
 }
 0x46dc44 => {
  { let v = 0x47bd30u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x479098u32); cpu.push(0x46dc50); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46dc59; continue; }
  pc = 0x46dc54; continue;
 }
 0x46dc54 => {
  { let v = 0x0u32; cpu.push(v); }
  let t = cpu.eax; cpu.push(0x46dc58); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46dc59 => {
  pc = 0x46dbf7; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046dc5e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46dc5e); }
 let mut pc: u32 = 0x46dc5e;
 loop { match pc {
 0x46dc5e => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) as i8 as i32 as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46dc6c); f_0046ebfe(cpu);
  { cpu.sub32(cpu.eax, 0x65u32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x46dc9e; continue; }
  pc = 0x46dc72; continue;
 }
 0x46dc72 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x482accu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x46dc8b; continue; }
  pc = 0x46dc7c; continue;
 }
 0x46dc7c => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) as i8 as i32 as u32; cpu.eax = v; }
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46dc87); f_0046f424(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x46dc9a; continue;
 }
 0x46dc8b => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4828c0u32); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x4u32; cpu.eax = v; }
  pc = 0x46dc9a; continue;
 }
 0x46dc9a => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x46dc72; continue; }
  pc = 0x46dc9e; continue;
 }
 0x46dc9e => {
  { let v: u8 = cpu.r8(0x482ad0u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x46dca9; continue;
 }
 0x46dca9 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.ecx as u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x46dca9; continue; }
  pc = 0x46dcb6; continue;
 }
 0x46dcb6 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046dcb8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46dcb8); }
 let mut pc: u32 = 0x46dcb8;
 loop { match pc {
 0x46dcb8 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x482ad0u32); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x46dcd4; continue; }
  pc = 0x46dcc8; continue;
 }
 0x46dcc8 => {
  { cpu.sub8((cpu.ecx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x46dcd4; continue; }
  pc = 0x46dccc; continue;
 }
 0x46dccc => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x46dcc8; continue; }
  pc = 0x46dcd4; continue;
 }
 0x46dcd4 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x46dd05; continue; }
  pc = 0x46dcdb; continue;
 }
 0x46dcdb => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x46dcee; continue; }
  pc = 0x46dce1; continue;
 }
 0x46dce1 => {
  { cpu.sub8((cpu.ecx as u8), 0x65u8); }
  if cpu.zf { pc = 0x46dcee; continue; }
  pc = 0x46dce6; continue;
 }
 0x46dce6 => {
  { cpu.sub8((cpu.ecx as u8), 0x45u8); }
  if cpu.zf { pc = 0x46dcee; continue; }
  pc = 0x46dceb; continue;
 }
 0x46dceb => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x46dcdb; continue;
 }
 0x46dcee => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  pc = 0x46dcf0; continue;
 }
 0x46dcf0 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x30u8); }
  if cpu.zf { pc = 0x46dcf0; continue; }
  pc = 0x46dcf6; continue;
 }
 0x46dcf6 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.edx as u8)); }
  if !cpu.zf { pc = 0x46dcfb; continue; }
  pc = 0x46dcfa; continue;
 }
 0x46dcfa => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  pc = 0x46dcfb; continue;
 }
 0x46dcfb => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  if !cpu.zf { pc = 0x46dcfb; continue; }
  pc = 0x46dd05; continue;
 }
 0x46dd05 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046dd06(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46dd06); }
 let mut pc: u32 = 0x46dd06;
 loop { match pc {
 0x46dd06 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.rf64(0x0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x479610u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if cpu.cf { pc = 0x46dd1b; continue; }
  pc = 0x46dd17; continue;
 }
 0x46dd17 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46dd1b => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046dd1e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46dd1e); }
 let mut pc: u32 = 0x46dd1e;
 loop { match pc {
 0x46dd1e => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  if cpu.zf { pc = 0x46dd47; continue; }
  pc = 0x46dd2c; continue;
 }
 0x46dd2c => {
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46dd35); f_00474c6e(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46dd47 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46dd50); f_00474c9b(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046dd5c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46dd5c); }
 let mut pc: u32 = 0x46dd5c;
 loop { match pc {
 0x46dd5c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x28u32); cpu.esp = v; }
  { let v: u32 = 0xffffffd8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.rf64(0x0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x46dd7a); f_00474d3f(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub32(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)), 0x2du32); }
  { let v: u8 = (cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u8 = ((!cpu.zf && cpu.sf == cpu.of)) as u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.edx); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x46dda2); f_00474cc8(cpu);
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x46ddb4); f_0046ddbd(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x30u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046ddbd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46ddbd); }
 let mut pc: u32 = 0x46ddbd;
 loop { match pc {
 0x46ddbd => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub8(cpu.r8(0x18u32.wrapping_add(cpu.ebp)), (cpu.ebx as u8)); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  if cpu.zf { pc = 0x46ddeb; continue; }
  pc = 0x46ddd0; continue;
 }
 0x46ddd0 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), cpu.ebx); }
  { let v: u8 = ((!cpu.zf && cpu.sf == cpu.of)) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), 0x2du32); }
  { let v: u8 = (cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edi); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46dde9); f_0046e05f(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x46ddeb; continue;
 }
 0x46ddeb => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), 0x2du32); }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  if !cpu.zf { pc = 0x46ddf8; continue; }
  pc = 0x46ddf2; continue;
 }
 0x46ddf2 => {
  { let v: u8 = 0x2du8; cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = 0x1u32.wrapping_add(cpu.edi); cpu.eax = v; }
  pc = 0x46ddf8; continue;
 }
 0x46ddf8 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x46de0f; continue; }
  pc = 0x46ddfd; continue;
 }
 0x46ddfd => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x482ad0u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x46de0f; continue;
 }
 0x46de0f => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.sub8(cpu.r8(0x18u32.wrapping_add(cpu.ebp)), (cpu.ebx as u8)); }
  { let v = 0x47bd58u32; cpu.push(v); }
  { let v: u8 = (cpu.zf) as u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x46de27); f_00474e60(cpu);
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), cpu.ebx); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  if cpu.zf { pc = 0x46de33; continue; }
  pc = 0x46de30; continue;
 }
 0x46de30 => {
  { let v: u8 = 0x45u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x46de33; continue;
 }
 0x46de33 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x30u8); }
  if cpu.zf { pc = 0x46de78; continue; }
  pc = 0x46de3c; continue;
 }
 0x46de3c => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  if !cpu.sf { pc = 0x46de47; continue; }
  pc = 0x46de42; continue;
 }
 0x46de42 => {
  { let v: u32 = cpu.neg32(cpu.ebx); cpu.ebx = v; }
  { let v: u8 = 0x2du8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x46de47; continue;
 }
 0x46de47 => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.ebx, 0x64u32); }
  if (cpu.sf != cpu.of) { pc = 0x46de5e; continue; }
  pc = 0x46de4d; continue;
 }
 0x46de4d => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v = 0x64u32; cpu.push(v); }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v = cpu.esi; cpu.idiv32(v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.esi; cpu.idiv32(v); }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  pc = 0x46de5e; continue;
 }
 0x46de5e => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.ebx, 0xau32); }
  if (cpu.sf != cpu.of) { pc = 0x46de75; continue; }
  pc = 0x46de64; continue;
 }
 0x46de64 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v = 0xau32; cpu.push(v); }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v = cpu.esi; cpu.idiv32(v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.esi; cpu.idiv32(v); }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  pc = 0x46de75; continue;
 }
 0x46de75 => {
  { let v: u8 = cpu.add8(cpu.r8(0x1u32.wrapping_add(cpu.ecx)), (cpu.ebx as u8)); cpu.w8(0x1u32.wrapping_add(cpu.ecx), v); }
  pc = 0x46de78; continue;
 }
 0x46de78 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046de7f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46de7f); }
 let mut pc: u32 = 0x46de7f;
 loop { match pc {
 0x46de7f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x28u32); cpu.esp = v; }
  { let v: u32 = 0xffffffd8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.rf64(0x0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x46de9d); f_00474d3f(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub32(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)), 0x2du32); }
  { let v: u8 = (cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46debc); f_00474cc8(cpu);
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x46decb); f_0046ded4(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046ded4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46ded4); }
 let mut pc: u32 = 0x46ded4;
 loop { match pc {
 0x46ded4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x14u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if cpu.zf { pc = 0x46df04; continue; }
  pc = 0x46deea; continue;
 }
 0x46deea => {
  { cpu.sub32(cpu.eax, cpu.r32(0xcu32.wrapping_add(cpu.ebp))); }
  if !cpu.zf { pc = 0x46df04; continue; }
  pc = 0x46deef; continue;
 }
 0x46deef => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), 0x2du32); }
  { let v: u8 = (cpu.zf) as u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.ebx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u8 = 0x30u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)) & 0x0u8; cpu.w8(0x1u32.wrapping_add(cpu.eax), v); }
  pc = 0x46df04; continue;
 }
 0x46df04 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), 0x2du32); }
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  if !cpu.zf { pc = 0x46df11; continue; }
  pc = 0x46df0b; continue;
 }
 0x46df0b => {
  { let v: u8 = 0x2du8; cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebx); cpu.edi = v; }
  pc = 0x46df11; continue;
 }
 0x46df11 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x46df28; continue; }
  pc = 0x46df18; continue;
 }
 0x46df18 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x46df20); f_0046e05f(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u8 = 0x30u8; cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x46df2a; continue;
 }
 0x46df28 => {
  { let v: u32 = cpu.edi.wrapping_add(cpu.eax); cpu.edi = v; }
  pc = 0x46df2a; continue;
 }
 0x46df2a => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x46df74; continue; }
  pc = 0x46df30; continue;
 }
 0x46df30 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x46df38); f_0046e05f(cpu);
  { let v: u8 = cpu.r8(0x482ad0u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.sf == cpu.of) { pc = 0x46df74; continue; }
  pc = 0x46df49; continue;
 }
 0x46df49 => {
  { cpu.sub8(cpu.r8(0x14u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if cpu.zf { pc = 0x46df53; continue; }
  pc = 0x46df4f; continue;
 }
 0x46df4f => {
  { let v: u32 = cpu.neg32(cpu.esi); cpu.esi = v; }
  pc = 0x46df5a; continue;
 }
 0x46df53 => {
  { let v: u32 = cpu.neg32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), cpu.esi); }
  if (cpu.sf != cpu.of) { pc = 0x46df5d; continue; }
  pc = 0x46df5a; continue;
 }
 0x46df5a => {
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x46df5d; continue;
 }
 0x46df5d => {
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x46df66); f_0046e05f(cpu);
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x30u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x46df71); f_00474580(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  pc = 0x46df74; continue;
 }
 0x46df74 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046df7b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46df7b); }
 let mut pc: u32 = 0x46df7b;
 loop { match pc {
 0x46df7b => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x28u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0xffffffd8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.rf64(0x0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x46df9b); f_00474d3f(cpu);
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub32(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)), 0x2du32); }
  { let v: u8 = (cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x46dfbd); f_00474cc8(cpu);
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x1cu32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub32(cpu.eax, 0xfffffffcu32); }
  if (cpu.sf != cpu.of) { pc = 0x46dff4; continue; }
  pc = 0x46dfce; continue;
 }
 0x46dfce => {
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if (cpu.sf == cpu.of) { pc = 0x46dff4; continue; }
  pc = 0x46dfd2; continue;
 }
 0x46dfd2 => {
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x46dfe0; continue; }
  pc = 0x46dfd6; continue;
 }
 0x46dfd6 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if !cpu.zf { pc = 0x46dfd6; continue; }
  pc = 0x46dfdd; continue;
 }
 0x46dfdd => {
  { let v: u8 = cpu.r8(0xfffffffeu32.wrapping_add(cpu.edi)) & (cpu.eax as u8); cpu.w8(0xfffffffeu32.wrapping_add(cpu.edi), v); }
  pc = 0x46dfe0; continue;
 }
 0x46dfe0 => {
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x46dfef); f_0046ded4(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  pc = 0x46e009; continue;
 }
 0x46dff4 => {
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x46e006); f_0046ddbd(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  pc = 0x46e009; continue;
 }
 0x46e009 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046e00e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46e00e); }
 let mut pc: u32 = 0x46e00e;
 loop { match pc {
 0x46e00e => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), 0x65u32); }
  if cpu.zf { pc = 0x46e049; continue; }
  pc = 0x46e017; continue;
 }
 0x46e017 => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), 0x45u32); }
  if cpu.zf { pc = 0x46e049; continue; }
  pc = 0x46e01d; continue;
 }
 0x46e01d => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), 0x66u32); }
  if !cpu.zf { pc = 0x46e036; continue; }
  pc = 0x46e023; continue;
 }
 0x46e023 => {
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x46e031); f_0046de7f(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46e036 => {
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x46e047); f_0046df7b(cpu);
  pc = 0x46e05a; continue;
 }
 0x46e049 => {
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x46e05a); f_0046dd5c(cpu);
  pc = 0x46e05a; continue;
 }
 0x46e05a => {
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046e05f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46e05f); }
 let mut pc: u32 = 0x46e05f;
 loop { match pc {
 0x46e05f => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x46e082; continue; }
  pc = 0x46e068; continue;
 }
 0x46e068 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x46e073); f_0046d830(cpu);
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.esi.wrapping_add(cpu.edi); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x46e07e); f_0046b170(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x46e082; continue;
 }
 0x46e082 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046e0cc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46e0cc); }
 let mut pc: u32 = 0x46e0cc;
 loop { match pc {
 0x46e0cc => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046e0d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46e0d0); }
 let mut pc: u32 = 0x46e0d0;
 loop { match pc {
 0x46e0d0 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.or32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0xffffffffu32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x46e0e0); f_0046e0e0(cpu);
  f_0046e0e0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046e0e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46e0e0); }
 let mut pc: u32 = 0x46e0e0;
 loop { match pc {
 0x46e084 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x47bd60u32; cpu.push(v); }
  { let v = 0x46c83cu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x46e0b3); f_0046ea13(cpu);
  { cpu.sub32(cpu.r32(0x60u32.wrapping_add(cpu.eax)), cpu.esi); }
  if cpu.zf { pc = 0x46e0d7; continue; }
  pc = 0x46e0b8; continue;
 }
 0x46e0b8 => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x46e0c4); f_0046ea13(cpu);
  let t = cpu.r32(0x60u32.wrapping_add(cpu.eax)); cpu.push(0x46e0c7); cpu.call(t);
  { let v: u32 = cpu.esi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x46e0d7; continue;
 }
 0x46e0d7 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x46e0e0); f_0046e0e0(cpu);
  pc = 0x46e0e0; continue;
 }
 0x46e0e0 => {
  pc = 0x474f59; continue;
 }
 0x474f59 => {
  { let v = 0xau32; cpu.push(v); }
  cpu.push(0x474f60); f_00473fad(cpu);
  { let v = 0x16u32; cpu.push(v); }
  cpu.push(0x474f67); f_004760c9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = 0x3u32; cpu.push(v); }
  cpu.push(0x474f70); f_0046c952(cpu);
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0xe06d7363u32); }
  if !cpu.zf { pc = 0x474f93; continue; }
  pc = 0x474f7f; continue;
 }
 0x474f7f => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.eax)), 0x3u32); }
  if !cpu.zf { pc = 0x474f93; continue; }
  pc = 0x474f85; continue;
 }
 0x474f85 => {
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.eax)), 0x19930520u32); }
  if !cpu.zf { pc = 0x474f93; continue; }
  pc = 0x474f8e; continue;
 }
 0x474f8e => {
  pc = 0x46e084; continue;
 }
 0x474f93 => {
  { let v: u32 = cpu.r32(0x48a82cu32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x474fb0; continue; }
  pc = 0x474f9c; continue;
 }
 0x474f9c => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x474fa2); f_0047500c(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x474fb0; continue; }
  pc = 0x474fa7; continue;
 }
 0x474fa7 => {
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x48a82cu32); cpu.push(0x474fae); cpu.call(t);
  pc = 0x474fb2; continue;
 }
 0x474fb0 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x474fb2; continue;
 }
 0x474fb2 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046e0e5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46e0e5); }
 let mut pc: u32 = 0x46e0e5;
 loop { match pc {
 0x46e0e5 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x47bd78u32; cpu.push(v); }
  { let v = 0x46c83cu32; cpu.push(v); }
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
  { let v: u32 = cpu.r32(0x4826e8u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46e12d; continue; }
  pc = 0x46e117; continue;
 }
 0x46e117 => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  let t = cpu.eax; cpu.push(0x46e120); cpu.call(t);
  pc = 0x46e129; continue;
 }
 0x46e129 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x46e12d; continue;
 }
 0x46e12d => {
  { let v: u32 = cpu.or32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0xffffffffu32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x46e136); f_0046e136(cpu);
  f_0046e136(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046e122(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46e122); }
 let mut pc: u32 = 0x46e122;
 loop { match pc {
 0x46e122 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046e126(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46e126); }
 let mut pc: u32 = 0x46e126;
 loop { match pc {
 0x46e126 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.or32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0xffffffffu32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x46e136); f_0046e136(cpu);
  f_0046e136(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046e136(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46e136); }
 let mut pc: u32 = 0x46e136;
 loop { match pc {
 0x46e084 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x47bd60u32; cpu.push(v); }
  { let v = 0x46c83cu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x46e0b3); f_0046ea13(cpu);
  { cpu.sub32(cpu.r32(0x60u32.wrapping_add(cpu.eax)), cpu.esi); }
  if cpu.zf { pc = 0x46e0d7; continue; }
  pc = 0x46e0b8; continue;
 }
 0x46e0b8 => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x46e0c4); f_0046ea13(cpu);
  let t = cpu.r32(0x60u32.wrapping_add(cpu.eax)); cpu.push(0x46e0c7); cpu.call(t);
  { let v: u32 = cpu.esi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x46e0d7; continue;
 }
 0x46e0d7 => {
  { let v: u32 = cpu.or32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0xffffffffu32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x46e0e0); f_0046e0e0(cpu);
  f_0046e0e0(cpu); return;
 }
 0x46e136 => {
  pc = 0x46e084; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046e13b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46e13b); }
 let mut pc: u32 = 0x46e13b;
 loop { match pc {
 0x46e13b => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x19930520u32; cpu.edi = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), cpu.edi); }
  if cpu.zf { pc = 0x46e151; continue; }
  pc = 0x46e14c; continue;
 }
 0x46e14c => {
  cpu.push(0x46e151); f_0046e0e5(cpu);
  pc = 0x46e151; continue;
 }
 0x46e151 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.eax)), 0x66u8); }
  if cpu.zf { pc = 0x46e179; continue; }
  pc = 0x46e15a; continue;
 }
 0x46e15a => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.esi)), 0x0u32); }
  if cpu.zf { pc = 0x46e1cf; continue; }
  pc = 0x46e160; continue;
 }
 0x46e160 => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x46e1cf; continue; }
  pc = 0x46e166; continue;
 }
 0x46e166 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x46e174); f_0046e490(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  pc = 0x46e1cf; continue;
 }
 0x46e179 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.esi)), 0x0u32); }
  if cpu.zf { pc = 0x46e1cf; continue; }
  pc = 0x46e17f; continue;
 }
 0x46e17f => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0xe06d7363u32); }
  if !cpu.zf { pc = 0x46e1b3; continue; }
  pc = 0x46e187; continue;
 }
 0x46e187 => {
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.eax)), cpu.edi); }
  if (cpu.cf || cpu.zf) { pc = 0x46e1b3; continue; }
  pc = 0x46e18c; continue;
 }
 0x46e18c => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x46e1b3; continue; }
  pc = 0x46e196; continue;
 }
 0x46e196 => {
  { let v: u32 = cpu.r8(0x24u32.wrapping_add(cpu.ebp)) as u32; cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.ecx; cpu.push(0x46e1ae); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  pc = 0x46e1d2; continue;
 }
 0x46e1b3 => {
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x24u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46e1cc); f_0046e1d6(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  pc = 0x46e1cf; continue;
 }
 0x46e1cf => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x46e1d2; continue;
 }
 0x46e1d2 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046e1d6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46e1d6); }
 let mut pc: u32 = 0x46e1d6;
 loop { match pc {
 0x46e084 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x47bd60u32; cpu.push(v); }
  { let v = 0x46c83cu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x46e0b3); f_0046ea13(cpu);
  { cpu.sub32(cpu.r32(0x60u32.wrapping_add(cpu.eax)), cpu.esi); }
  if cpu.zf { pc = 0x46e0d7; continue; }
  pc = 0x46e0b8; continue;
 }
 0x46e0b8 => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x46e0c4); f_0046ea13(cpu);
  let t = cpu.r32(0x60u32.wrapping_add(cpu.eax)); cpu.push(0x46e0c7); cpu.call(t);
  { let v: u32 = cpu.esi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x46e0d7; continue;
 }
 0x46e0d7 => {
  { let v: u32 = cpu.or32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0xffffffffu32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x46e0e0); f_0046e0e0(cpu);
  f_0046e0e0(cpu); return;
 }
 0x46e1d6 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0xffffffecu32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  if (cpu.sf != cpu.of) { pc = 0x46e1f6; continue; }
  pc = 0x46e1ee; continue;
 }
 0x46e1ee => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x4u32.wrapping_add(cpu.ecx))); }
  if (cpu.sf != cpu.of) { pc = 0x46e1fb; continue; }
  pc = 0x46e1f6; continue;
 }
 0x46e1f6 => {
  cpu.push(0x46e1fb); f_0046e0e5(cpu);
  pc = 0x46e1fb; continue;
 }
 0x46e1fb => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = 0xe06d7363u32; cpu.ebx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x19930520u32; cpu.edi = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), cpu.ebx); }
  if !cpu.zf { pc = 0x46e35e; continue; }
  pc = 0x46e213; continue;
 }
 0x46e213 => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.esi)), 0x3u32); }
  if !cpu.zf { pc = 0x46e27b; continue; }
  pc = 0x46e219; continue;
 }
 0x46e219 => {
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.esi)), cpu.edi); }
  if !cpu.zf { pc = 0x46e27b; continue; }
  pc = 0x46e21e; continue;
 }
 0x46e21e => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.esi)), 0x0u32); }
  if !cpu.zf { pc = 0x46e27b; continue; }
  pc = 0x46e224; continue;
 }
 0x46e224 => {
  cpu.push(0x46e229); f_0046ea13(cpu);
  { cpu.sub32(cpu.r32(0x6cu32.wrapping_add(cpu.eax)), 0x0u32); }
  if cpu.zf { pc = 0x46e359; continue; }
  pc = 0x46e233; continue;
 }
 0x46e233 => {
  cpu.push(0x46e238); f_0046ea13(cpu);
  { let v: u32 = cpu.r32(0x6cu32.wrapping_add(cpu.eax)); cpu.esi = v; }
  cpu.push(0x46e240); f_0046ea13(cpu);
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0x1u8; cpu.w8(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x46e252); f_00474fd4(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x46e25d; continue; }
  pc = 0x46e258; continue;
 }
 0x46e258 => {
  cpu.push(0x46e25d); f_0046e0e5(cpu);
  pc = 0x46e25d; continue;
 }
 0x46e25d => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), cpu.ebx); }
  if !cpu.zf { pc = 0x46e35e; continue; }
  pc = 0x46e265; continue;
 }
 0x46e265 => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.esi)), 0x3u32); }
  if !cpu.zf { pc = 0x46e27b; continue; }
  pc = 0x46e26b; continue;
 }
 0x46e26b => {
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.esi)), cpu.edi); }
  if !cpu.zf { pc = 0x46e27b; continue; }
  pc = 0x46e270; continue;
 }
 0x46e270 => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.esi)), 0x0u32); }
  if !cpu.zf { pc = 0x46e27b; continue; }
  pc = 0x46e276; continue;
 }
 0x46e276 => {
  cpu.push(0x46e27b); f_0046e0e5(cpu);
  pc = 0x46e27b; continue;
 }
 0x46e27b => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), cpu.ebx); }
  if !cpu.zf { pc = 0x46e35e; continue; }
  pc = 0x46e283; continue;
 }
 0x46e283 => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.esi)), 0x3u32); }
  if !cpu.zf { pc = 0x46e35e; continue; }
  pc = 0x46e28d; continue;
 }
 0x46e28d => {
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.esi)), cpu.edi); }
  if !cpu.zf { pc = 0x46e35e; continue; }
  pc = 0x46e296; continue;
 }
 0x46e296 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x46e2ad); f_00469f39(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x46e2b2; continue;
 }
 0x46e2b2 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp))); }
  if !cpu.cf { pc = 0x46e349; continue; }
  pc = 0x46e2be; continue;
 }
 0x46e2be => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ebx)), cpu.edi); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x46e33e; continue; }
  pc = 0x46e2c2; continue;
 }
 0x46e2c2 => {
  { cpu.sub32(cpu.edi, cpu.r32(0x4u32.wrapping_add(cpu.ebx))); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x46e33e; continue; }
  pc = 0x46e2c7; continue;
 }
 0x46e2c7 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x46e33b; continue; }
  pc = 0x46e2d7; continue;
 }
 0x46e2d7 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x46e308; continue; }
  pc = 0x46e2e9; continue;
 }
 0x46e2e9 => {
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x46e2f6); f_0046e433(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x46e317; continue; }
  pc = 0x46e2fd; continue;
 }
 0x46e2fd => {
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { cpu.sub32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)), cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x46e2e9; continue; }
  pc = 0x46e308; continue;
 }
 0x46e308 => {
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)).wrapping_add(0x10u32); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x46e2d7; continue; }
  pc = 0x46e315; continue;
 }
 0x46e315 => {
  pc = 0x46e33b; continue;
 }
 0x46e317 => {
  { let v = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x24u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x46e338); f_0046e544(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x2cu32); cpu.esp = v; }
  pc = 0x46e33b; continue;
 }
 0x46e33b => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  pc = 0x46e33e; continue;
 }
 0x46e33e => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx.wrapping_add(0x14u32); cpu.ebx = v; }
  pc = 0x46e2b2; continue;
 }
 0x46e349 => {
  { cpu.sub8(cpu.r8(0x1cu32.wrapping_add(cpu.ebp)), 0x0u8); }
  if cpu.zf { pc = 0x46e359; continue; }
  pc = 0x46e34f; continue;
 }
 0x46e34f => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x46e357); f_0046e8c8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x46e359; continue;
 }
 0x46e359 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46e35e => {
  { cpu.sub8(cpu.r8(0x1cu32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x46e384; continue; }
  pc = 0x46e364; continue;
 }
 0x46e364 => {
  { let v = cpu.r32(0x24u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x46e37f); f_0046e389(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  pc = 0x46e359; continue;
 }
 0x46e384 => {
  pc = 0x46e084; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046e389(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46e389); }
 let mut pc: u32 = 0x46e389;
 loop { match pc {
 0x46e389 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x46e395); f_0046ea13(cpu);
  { cpu.sub32(cpu.r32(0x68u32.wrapping_add(cpu.eax)), 0x0u32); }
  if cpu.zf { pc = 0x46e3bc; continue; }
  pc = 0x46e39b; continue;
 }
 0x46e39b => {
  { let v = cpu.r32(0x24u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x46e3b5); f_00469e0e(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x1cu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x46e42f; continue; }
  pc = 0x46e3bc; continue;
 }
 0x46e3bc => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x46e3d3); f_00469f39(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x46e3d8; continue;
 }
 0x46e3d8 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); }
  if !cpu.cf { pc = 0x46e42f; continue; }
  pc = 0x46e3e0; continue;
 }
 0x46e3e0 => {
  { cpu.sub32(cpu.edi, cpu.r32(0x0u32.wrapping_add(cpu.esi))); }
  if (cpu.sf != cpu.of) { pc = 0x46e427; continue; }
  pc = 0x46e3e4; continue;
 }
 0x46e3e4 => {
  { cpu.sub32(cpu.edi, cpu.r32(0x4u32.wrapping_add(cpu.esi))); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x46e427; continue; }
  pc = 0x46e3e9; continue;
 }
 0x46e3e9 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 4u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x46e401; continue; }
  pc = 0x46e3fb; continue;
 }
 0x46e3fb => {
  { cpu.sub8(cpu.r8(0x8u32.wrapping_add(cpu.ecx)), 0x0u8); }
  if !cpu.zf { pc = 0x46e427; continue; }
  pc = 0x46e401; continue;
 }
 0x46e401 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_add(0xfffffff0u32); cpu.eax = v; }
  { let v = cpu.r32(0x24u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x46e424); f_0046e544(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x2cu32); cpu.esp = v; }
  pc = 0x46e427; continue;
 }
 0x46e427 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi.wrapping_add(0x14u32); cpu.esi = v; }
  pc = 0x46e3d8; continue;
 }
 0x46e42f => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046e433(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46e433); }
 let mut pc: u32 = 0x46e433;
 loop { match pc {
 0x46e433 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46e48a; continue; }
  pc = 0x46e440; continue;
 }
 0x46e440 => {
  { cpu.sub8(cpu.r8(0x8u32.wrapping_add(cpu.eax)), 0x0u8); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.eax); cpu.edx = v; }
  if cpu.zf { pc = 0x46e48a; continue; }
  pc = 0x46e449; continue;
 }
 0x46e449 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.zf { pc = 0x46e464; continue; }
  pc = 0x46e454; continue;
 }
 0x46e454 => {
  { let v: u32 = cpu.ecx.wrapping_add(0x8u32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x46e45e); f_004745e0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x46e486; continue; }
  pc = 0x46e464; continue;
 }
 0x46e464 => {
  { cpu.and8(cpu.r8(0x0u32.wrapping_add(cpu.esi)), 0x2u8); }
  if cpu.zf { pc = 0x46e46e; continue; }
  pc = 0x46e469; continue;
 }
 0x46e469 => {
  { cpu.and8(cpu.r8(0x0u32.wrapping_add(cpu.edi)), 0x8u8); }
  if cpu.zf { pc = 0x46e486; continue; }
  pc = 0x46e46e; continue;
 }
 0x46e46e => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.and8((cpu.eax as u8), 0x1u8); }
  if cpu.zf { pc = 0x46e47d; continue; }
  pc = 0x46e478; continue;
 }
 0x46e478 => {
  { cpu.and8(cpu.r8(0x0u32.wrapping_add(cpu.edi)), 0x1u8); }
  if cpu.zf { pc = 0x46e486; continue; }
  pc = 0x46e47d; continue;
 }
 0x46e47d => {
  { cpu.and8((cpu.eax as u8), 0x2u8); }
  if cpu.zf { pc = 0x46e48a; continue; }
  pc = 0x46e481; continue;
 }
 0x46e481 => {
  { cpu.and8(cpu.r8(0x0u32.wrapping_add(cpu.edi)), 0x2u8); }
  if !cpu.zf { pc = 0x46e48a; continue; }
  pc = 0x46e486; continue;
 }
 0x46e486 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x46e48d; continue;
 }
 0x46e48a => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x46e48d; continue;
 }
 0x46e48d => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046e490(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46e490); }
 let mut pc: u32 = 0x46e490;
 loop { match pc {
 0x46e490 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x47bd90u32; cpu.push(v); }
  { let v = 0x46c83cu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  pc = 0x46e4c2; continue;
 }
 0x46e4c2 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x14u32.wrapping_add(cpu.ebp))); }
  if cpu.zf { pc = 0x46e51c; continue; }
  pc = 0x46e4c7; continue;
 }
 0x46e4c7 => {
  { cpu.sub32(cpu.esi, 0xffffffffu32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x46e4d1; continue; }
  pc = 0x46e4cc; continue;
 }
 0x46e4cc => {
  { cpu.sub32(cpu.esi, cpu.r32(0x4u32.wrapping_add(cpu.edi))); }
  if (cpu.sf != cpu.of) { pc = 0x46e4d6; continue; }
  pc = 0x46e4d1; continue;
 }
 0x46e4d1 => {
  cpu.push(0x46e4d6); f_0046e0e5(cpu);
  pc = 0x46e4d6; continue;
 }
 0x46e4d6 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(8))); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46e4f1; continue; }
  pc = 0x46e4e5; continue;
 }
 0x46e4e5 => {
  { let v = 0x103u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46e4f1); f_0046e960(cpu);
  pc = 0x46e4f1; continue;
 }
 0x46e4f1 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x46e511; continue;
 }
 0x46e511 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(8))); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x46e4c2; continue;
 }
 0x46e51c => {
  { let v: u32 = cpu.esi; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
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
pub fn f_0046e4f7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46e4f7); }
 let mut pc: u32 = 0x46e4f7;
 loop { match pc {
 0x46e4f7 => {
  { let v = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x46e4ff); f_0046e52e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046e501(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46e501); }
 let mut pc: u32 = 0x46e501;
 loop { match pc {
 0x46e4c2 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x14u32.wrapping_add(cpu.ebp))); }
  if cpu.zf { pc = 0x46e51c; continue; }
  pc = 0x46e4c7; continue;
 }
 0x46e4c7 => {
  { cpu.sub32(cpu.esi, 0xffffffffu32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x46e4d1; continue; }
  pc = 0x46e4cc; continue;
 }
 0x46e4cc => {
  { cpu.sub32(cpu.esi, cpu.r32(0x4u32.wrapping_add(cpu.edi))); }
  if (cpu.sf != cpu.of) { pc = 0x46e4d6; continue; }
  pc = 0x46e4d1; continue;
 }
 0x46e4d1 => {
  cpu.push(0x46e4d6); f_0046e0e5(cpu);
  pc = 0x46e4d6; continue;
 }
 0x46e4d6 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(8))); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46e4f1; continue; }
  pc = 0x46e4e5; continue;
 }
 0x46e4e5 => {
  { let v = 0x103u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46e4f1); f_0046e960(cpu);
  pc = 0x46e4f1; continue;
 }
 0x46e4f1 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x46e511; continue;
 }
 0x46e501 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  pc = 0x46e511; continue;
 }
 0x46e511 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(8))); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x46e4c2; continue;
 }
 0x46e51c => {
  { let v: u32 = cpu.esi; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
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
pub fn f_0046e52e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46e52e); }
 let mut pc: u32 = 0x46e52e;
 loop { match pc {
 0x46e084 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x47bd60u32; cpu.push(v); }
  { let v = 0x46c83cu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x46e0b3); f_0046ea13(cpu);
  { cpu.sub32(cpu.r32(0x60u32.wrapping_add(cpu.eax)), cpu.esi); }
  if cpu.zf { pc = 0x46e0d7; continue; }
  pc = 0x46e0b8; continue;
 }
 0x46e0b8 => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x46e0c4); f_0046ea13(cpu);
  let t = cpu.r32(0x60u32.wrapping_add(cpu.eax)); cpu.push(0x46e0c7); cpu.call(t);
  { let v: u32 = cpu.esi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x46e0d7; continue;
 }
 0x46e0d7 => {
  { let v: u32 = cpu.or32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0xffffffffu32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x46e0e0); f_0046e0e0(cpu);
  f_0046e0e0(cpu); return;
 }
 0x46e52e => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0xe06d7363u32); }
  if cpu.zf { pc = 0x46e53f; continue; }
  pc = 0x46e53c; continue;
 }
 0x46e53c => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46e53f => {
  pc = 0x46e084; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046e544(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46e544); }
 let mut pc: u32 = 0x46e544;
 loop { match pc {
 0x46e544 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { cpu.sub32(cpu.r32(0x20u32.wrapping_add(cpu.ebp)), 0x0u32); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  if cpu.zf { pc = 0x46e566; continue; }
  pc = 0x46e556; continue;
 }
 0x46e556 => {
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x46e563); f_0046e704(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x46e566; continue;
 }
 0x46e566 => {
  { cpu.sub32(cpu.r32(0x2cu32.wrapping_add(cpu.ebp)), 0x0u32); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  if !cpu.zf { pc = 0x46e572; continue; }
  pc = 0x46e56f; continue;
 }
 0x46e56f => {
  { let v = cpu.edi; cpu.push(v); }
  pc = 0x46e575; continue;
 }
 0x46e572 => {
  { let v = cpu.r32(0x2cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  pc = 0x46e575; continue;
 }
 0x46e575 => {
  cpu.push(0x46e57a); f_00469d10(cpu);
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x46e58b); f_0046e490(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = 0x100u32; cpu.push(v); }
  { let v = cpu.r32(0x28u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x46e5ac); f_0046e5bf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x2cu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46e5ba; continue; }
  pc = 0x46e5b3; continue;
 }
 0x46e5b3 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46e5ba); f_00469cce(cpu);
  pc = 0x46e5ba; continue;
 }
 0x46e5ba => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046e5bf(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46e5bf); }
 let mut pc: u32 = 0x46e5bf;
 loop { match pc {
 0x46e5bf => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x47bda0u32; cpu.push(v); }
  { let v = 0x46c83cu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x1cu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x46e5fd); f_0046ea13(cpu);
  { let v: u32 = cpu.r32(0x6cu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x46e608); f_0046ea13(cpu);
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x46e613); f_0046ea13(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x6cu32.wrapping_add(cpu.eax), v); }
  cpu.push(0x46e61e); f_0046ea13(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x70u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x46e63f); f_00469d95(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.or32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0xffffffffu32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x46e652); f_0046e68c(cpu);
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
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
pub fn f_0046e664(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46e664); }
 let mut pc: u32 = 0x46e664;
 loop { match pc {
 0x46e664 => {
  { let v = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x46e66c); f_0046e6da(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046e66e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46e66e); }
 let mut pc: u32 = 0x46e66e;
 loop { match pc {
 0x46e655 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46e66e => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46e680); f_00469ff6(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x46e655; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046e686(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46e686); }
 let mut pc: u32 = 0x46e686;
 loop { match pc {
 0x46e686 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  f_0046e68c(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046e68c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46e68c); }
 let mut pc: u32 = 0x46e68c;
 loop { match pc {
 0x46e68c => {
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.esi), v); }
  cpu.push(0x46e697); f_0046ea13(cpu);
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x6cu32.wrapping_add(cpu.eax), v); }
  cpu.push(0x46e6a2); f_0046ea13(cpu);
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x70u32.wrapping_add(cpu.eax), v); }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edi)), 0xe06d7363u32); }
  if !cpu.zf { pc = 0x46e6d9; continue; }
  pc = 0x46e6b0; continue;
 }
 0x46e6b0 => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.edi)), 0x3u32); }
  if !cpu.zf { pc = 0x46e6d9; continue; }
  pc = 0x46e6b6; continue;
 }
 0x46e6b6 => {
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.edi)), 0x19930520u32); }
  if !cpu.zf { pc = 0x46e6d9; continue; }
  pc = 0x46e6bf; continue;
 }
 0x46e6bf => {
  { cpu.sub32(cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x46e6d9; continue; }
  pc = 0x46e6c5; continue;
 }
 0x46e6c5 => {
  { cpu.sub32(cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x46e6d9; continue; }
  pc = 0x46e6cb; continue;
 }
 0x46e6cb => {
  cpu.push(0x46e6d0); f_0046a05e(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x46e6d7); f_0046e8c8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x46e6d9; continue;
 }
 0x46e6d9 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046e6da(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46e6da); }
 let mut pc: u32 = 0x46e6da;
 loop { match pc {
 0x46e6da => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0xe06d7363u32); }
  if !cpu.zf { pc = 0x46e701; continue; }
  pc = 0x46e6e8; continue;
 }
 0x46e6e8 => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.eax)), 0x3u32); }
  if !cpu.zf { pc = 0x46e701; continue; }
  pc = 0x46e6ee; continue;
 }
 0x46e6ee => {
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.eax)), 0x19930520u32); }
  if !cpu.zf { pc = 0x46e701; continue; }
  pc = 0x46e6f7; continue;
 }
 0x46e6f7 => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.eax)), 0x0u32); }
  if !cpu.zf { pc = 0x46e701; continue; }
  pc = 0x46e6fd; continue;
 }
 0x46e6fd => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46e701 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046e704(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46e704); }
 let mut pc: u32 = 0x46e704;
 loop { match pc {
 0x46e704 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x47bdb8u32; cpu.push(v); }
  { let v = 0x46c83cu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46e8ad; continue; }
  pc = 0x46e738; continue;
 }
 0x46e738 => {
  { cpu.sub8(cpu.r8(0x8u32.wrapping_add(cpu.eax)), 0x0u8); }
  if cpu.zf { pc = 0x46e8ad; continue; }
  pc = 0x46e742; continue;
 }
 0x46e742 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46e8ad; continue; }
  pc = 0x46e74d; continue;
 }
 0x46e74d => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(1)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.and8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), 0x8u8); }
  if cpu.zf { pc = 0x46e7a1; continue; }
  pc = 0x46e75d; continue;
 }
 0x46e75d => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x46e76a); f_00474fd4(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46e8a4; continue; }
  pc = 0x46e774; continue;
 }
 0x46e774 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x46e77c); f_00474ff0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46e8a4; continue; }
  pc = 0x46e786; continue;
 }
 0x46e786 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x8u32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  pc = 0x46e792; continue;
 }
 0x46e792 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46e798); f_0046e92f(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x46e8a9; continue;
 }
 0x46e7a1 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { cpu.and8(cpu.r8(0x0u32.wrapping_add(cpu.esi)), 0x1u8); }
  if cpu.zf { pc = 0x46e7fb; continue; }
  pc = 0x46e7a9; continue;
 }
 0x46e7a9 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebx)); cpu.push(v); }
  cpu.push(0x46e7b6); f_00474fd4(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46e8a4; continue; }
  pc = 0x46e7c0; continue;
 }
 0x46e7c0 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x46e7c8); f_00474ff0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46e8a4; continue; }
  pc = 0x46e7d2; continue;
 }
 0x46e7d2 => {
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebx)); cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x46e7de); f_0046b170(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.esi)), 0x4u32); }
  if !cpu.zf { pc = 0x46e8a9; continue; }
  pc = 0x46e7eb; continue;
 }
 0x46e7eb => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46e8a9; continue; }
  pc = 0x46e7f5; continue;
 }
 0x46e7f5 => {
  { let v: u32 = cpu.esi.wrapping_add(0x8u32); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  pc = 0x46e792; continue;
 }
 0x46e7fb => {
  { cpu.sub32(cpu.r32(0x18u32.wrapping_add(cpu.esi)), 0x0u32); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebx)); cpu.push(v); }
  if !cpu.zf { pc = 0x46e843; continue; }
  pc = 0x46e809; continue;
 }
 0x46e809 => {
  cpu.push(0x46e80e); f_00474fd4(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46e8a4; continue; }
  pc = 0x46e818; continue;
 }
 0x46e818 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x46e820); f_00474ff0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46e8a4; continue; }
  pc = 0x46e826; continue;
 }
 0x46e826 => {
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v: u32 = cpu.esi.wrapping_add(0x8u32); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebx)); cpu.push(v); }
  cpu.push(0x46e835); f_0046e92f(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x46e83e); f_0046b170(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x46e8a9; continue;
 }
 0x46e843 => {
  cpu.push(0x46e848); f_00474fd4(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46e8a4; continue; }
  pc = 0x46e84e; continue;
 }
 0x46e84e => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x46e856); f_00474ff0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46e8a4; continue; }
  pc = 0x46e85c; continue;
 }
 0x46e85c => {
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x46e864); f_0047500c(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46e8a4; continue; }
  pc = 0x46e869; continue;
 }
 0x46e869 => {
  { cpu.and8(cpu.r8(0x0u32.wrapping_add(cpu.esi)), 0x4u8); }
  if cpu.zf { pc = 0x46e88a; continue; }
  pc = 0x46e86e; continue;
 }
 0x46e86e => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebx)); cpu.push(v); }
  cpu.push(0x46e87c); f_0046e92f(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x46e888); f_00469d09(cpu);
  pc = 0x46e8a9; continue;
 }
 0x46e88a => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebx)); cpu.push(v); }
  cpu.push(0x46e896); f_0046e92f(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x46e8a2); f_00469d02(cpu);
  pc = 0x46e8a9; continue;
 }
 0x46e8a4 => {
  cpu.push(0x46e8a9); f_0046e0e5(cpu);
  pc = 0x46e8a9; continue;
 }
 0x46e8a9 => {
  { let v: u32 = cpu.or32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0xffffffffu32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x46e8ad; continue;
 }
 0x46e8ad => {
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
pub fn f_0046e8bc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46e8bc); }
 let mut pc: u32 = 0x46e8bc;
 loop { match pc {
 0x46e8bc => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046e8c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46e8c0); }
 let mut pc: u32 = 0x46e8c0;
 loop { match pc {
 0x46e084 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x47bd60u32; cpu.push(v); }
  { let v = 0x46c83cu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x46e0b3); f_0046ea13(cpu);
  { cpu.sub32(cpu.r32(0x60u32.wrapping_add(cpu.eax)), cpu.esi); }
  if cpu.zf { pc = 0x46e0d7; continue; }
  pc = 0x46e0b8; continue;
 }
 0x46e0b8 => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x46e0c4); f_0046ea13(cpu);
  let t = cpu.r32(0x60u32.wrapping_add(cpu.eax)); cpu.push(0x46e0c7); cpu.call(t);
  { let v: u32 = cpu.esi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x46e0d7; continue;
 }
 0x46e0d7 => {
  { let v: u32 = cpu.or32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0xffffffffu32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x46e0e0); f_0046e0e0(cpu);
  f_0046e0e0(cpu); return;
 }
 0x46e8c0 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.esp = v; }
  pc = 0x46e084; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046e8c8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46e8c8); }
 let mut pc: u32 = 0x46e8c8;
 loop { match pc {
 0x46e8c8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x47bdc8u32; cpu.push(v); }
  { let v = 0x46c83cu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46e90f; continue; }
  pc = 0x46e8f4; continue;
 }
 0x46e8f4 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x46e90f; continue; }
  pc = 0x46e8fe; continue;
 }
 0x46e8fe => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.push(v); }
  cpu.push(0x46e90b); f_00469d02(cpu);
  { let v: u32 = cpu.or32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0xffffffffu32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x46e90f; continue;
 }
 0x46e90f => {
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
pub fn f_0046e91e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46e91e); }
 let mut pc: u32 = 0x46e91e;
 loop { match pc {
 0x46e91e => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub8(cpu.r8(0xcu32.wrapping_add(cpu.ebp)), (cpu.eax as u8)); }
  { let v: u8 = (!cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046e927(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46e927); }
 let mut pc: u32 = 0x46e927;
 loop { match pc {
 0x46e084 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x47bd60u32; cpu.push(v); }
  { let v = 0x46c83cu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x46e0b3); f_0046ea13(cpu);
  { cpu.sub32(cpu.r32(0x60u32.wrapping_add(cpu.eax)), cpu.esi); }
  if cpu.zf { pc = 0x46e0d7; continue; }
  pc = 0x46e0b8; continue;
 }
 0x46e0b8 => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x46e0c4); f_0046ea13(cpu);
  let t = cpu.r32(0x60u32.wrapping_add(cpu.eax)); cpu.push(0x46e0c7); cpu.call(t);
  { let v: u32 = cpu.esi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x46e0d7; continue;
 }
 0x46e0d7 => {
  { let v: u32 = cpu.or32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0xffffffffu32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x46e0e0); f_0046e0e0(cpu);
  f_0046e0e0(cpu); return;
 }
 0x46e927 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.esp = v; }
  pc = 0x46e084; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046e92f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46e92f); }
 let mut pc: u32 = 0x46e92f;
 loop { match pc {
 0x46e92f => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if (cpu.sf != cpu.of) { pc = 0x46e950; continue; }
  pc = 0x46e943; continue;
 }
 0x46e943 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(1))); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.edx); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.eax, cpu.ecx); cpu.eax = v; }
  pc = 0x46e950; continue;
 }
 0x46e950 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046e960(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46e960); }
 let mut pc: u32 = 0x46e960;
 loop { match pc {
 0x46e960 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0xcu32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ebp = v; }
  cpu.push(0x46e983); f_0046a081(cpu);
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.eax; cpu.push(0x46e987); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ebp; cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ebp = v; }
  { cpu.sub32(cpu.ecx, 0x100u32); }
  if !cpu.zf { pc = 0x46e99f; continue; }
  pc = 0x46e99a; continue;
 }
 0x46e99a => {
  { let v: u32 = 0x2u32; cpu.ecx = v; }
  pc = 0x46e99f; continue;
 }
 0x46e99f => {
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x46e9a5); f_0046a081(cpu);
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046e9ac(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46e9ac); }
 let mut pc: u32 = 0x46e9ac;
 loop { match pc {
 0x46e9ac => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x46e9b2); f_0046eb5f(cpu);
  let t = cpu.r32(0x479114u32); cpu.push(0x46e9b8); cpu.call(t);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.eax; cpu.w32(0x4826f0u32, v); }
  if cpu.zf { pc = 0x46e9fc; continue; }
  pc = 0x46e9c2; continue;
 }
 0x46e9c2 => {
  { let v = 0x74u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x46e9cb); f_0046cb94(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x46e9fc; continue; }
  pc = 0x46e9d3; continue;
 }
 0x46e9d3 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x4826f0u32); cpu.push(v); }
  let t = cpu.r32(0x47912cu32); cpu.push(0x46e9e0); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46e9fc; continue; }
  pc = 0x46e9e4; continue;
 }
 0x46e9e4 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x46e9ea); f_0046ea00(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  let t = cpu.r32(0x479130u32); cpu.push(0x46e9f1); cpu.call(t);
  { let v: u32 = cpu.or32(cpu.r32(0x4u32.wrapping_add(cpu.esi)), 0xffffffffu32); cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46e9fc => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046ea00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46ea00); }
 let mut pc: u32 = 0x46ea00;
 loop { match pc {
 0x46ea00 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x482e00u32; cpu.w32(0x50u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x1u32; cpu.w32(0x14u32.wrapping_add(cpu.eax), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046ea13(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46ea13); }
 let mut pc: u32 = 0x46ea13;
 loop { match pc {
 0x46ea13 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0x479070u32); cpu.push(0x46ea1b); cpu.call(t);
  { let v = cpu.r32(0x4826f0u32); cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  let t = cpu.r32(0x47910cu32); cpu.push(0x46ea29); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x46ea6e; continue; }
  pc = 0x46ea2f; continue;
 }
 0x46ea2f => {
  { let v = 0x74u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x46ea38); f_0046cb94(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x46ea66; continue; }
  pc = 0x46ea40; continue;
 }
 0x46ea40 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x4826f0u32); cpu.push(v); }
  let t = cpu.r32(0x47912cu32); cpu.push(0x46ea4d); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46ea66; continue; }
  pc = 0x46ea51; continue;
 }
 0x46ea51 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x46ea57); f_0046ea00(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  let t = cpu.r32(0x479130u32); cpu.push(0x46ea5e); cpu.call(t);
  { let v: u32 = cpu.or32(cpu.r32(0x4u32.wrapping_add(cpu.esi)), 0xffffffffu32); cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x46ea6e; continue;
 }
 0x46ea66 => {
  { let v = 0x10u32; cpu.push(v); }
  cpu.push(0x46ea6d); f_0046c568(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x46ea6e; continue;
 }
 0x46ea6e => {
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0x479110u32); cpu.push(0x46ea75); cpu.call(t);
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046ea7a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46ea7a); }
 let mut pc: u32 = 0x46ea7a;
 loop { match pc {
 0x46ea7a => {
  { let v: u32 = cpu.r32(0x4826f0u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x46eb19; continue; }
  pc = 0x46ea88; continue;
 }
 0x46ea88 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x46ea9e; continue; }
  pc = 0x46ea91; continue;
 }
 0x46ea91 => {
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x47910cu32); cpu.push(0x46ea98); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x46eb0a; continue; }
  pc = 0x46ea9e; continue;
 }
 0x46ea9e => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46eaac; continue; }
  pc = 0x46eaa5; continue;
 }
 0x46eaa5 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46eaab); f_0046c09b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x46eaac; continue;
 }
 0x46eaac => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46eaba; continue; }
  pc = 0x46eab3; continue;
 }
 0x46eab3 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46eab9); f_0046c09b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x46eaba; continue;
 }
 0x46eaba => {
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46eac8; continue; }
  pc = 0x46eac1; continue;
 }
 0x46eac1 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46eac7); f_0046c09b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x46eac8; continue;
 }
 0x46eac8 => {
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46ead6; continue; }
  pc = 0x46eacf; continue;
 }
 0x46eacf => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46ead5); f_0046c09b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x46ead6; continue;
 }
 0x46ead6 => {
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46eae4; continue; }
  pc = 0x46eadd; continue;
 }
 0x46eadd => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46eae3); f_0046c09b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x46eae4; continue;
 }
 0x46eae4 => {
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46eaf2; continue; }
  pc = 0x46eaeb; continue;
 }
 0x46eaeb => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46eaf1); f_0046c09b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x46eaf2; continue;
 }
 0x46eaf2 => {
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x482e00u32); }
  if cpu.zf { pc = 0x46eb03; continue; }
  pc = 0x46eafc; continue;
 }
 0x46eafc => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46eb02); f_0046c09b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x46eb03; continue;
 }
 0x46eb03 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x46eb09); f_0046c09b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x46eb0a; continue;
 }
 0x46eb0a => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x4826f0u32); cpu.push(v); }
  let t = cpu.r32(0x47912cu32); cpu.push(0x46eb18); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x46eb19; continue;
 }
 0x46eb19 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046eb1a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46eb1a); }
 let mut pc: u32 = 0x46eb1a;
 loop { match pc {
 0x46eb1a => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x46eb22); f_0046eb88(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x46eb2c); f_00472c64(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x46eb42; continue; }
  pc = 0x46eb32; continue;
 }
 0x46eb32 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v = 0x9u32; cpu.push(v); }
  { let v: u32 = cpu.sub32(cpu.esi, 0x9u32); cpu.esi = v; }
  cpu.push(0x46eb3f); f_0046ebe9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x46eb5b; continue;
 }
 0x46eb42 => {
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x46eb49); f_0046ebe9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x48ae00u32); cpu.push(v); }
  let t = cpu.r32(0x479108u32); cpu.push(0x46eb59); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x46eb5b; continue;
 }
 0x46eb5b => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046eb5f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46eb5f); }
 let mut pc: u32 = 0x46eb5f;
 loop { match pc {
 0x46eb5f => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4790c0u32); cpu.esi = v; }
  { let v = cpu.r32(0x482738u32); cpu.push(v); }
  let t = cpu.esi; cpu.push(0x46eb6e); cpu.call(t);
  { let v = cpu.r32(0x482728u32); cpu.push(v); }
  let t = cpu.esi; cpu.push(0x46eb76); cpu.call(t);
  { let v = cpu.r32(0x482718u32); cpu.push(v); }
  let t = cpu.esi; cpu.push(0x46eb7e); cpu.call(t);
  { let v = cpu.r32(0x4826f8u32); cpu.push(v); }
  let t = cpu.esi; cpu.push(0x46eb86); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046eb88(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46eb88); }
 let mut pc: u32 = 0x46eb88;
 loop { match pc {
 0x46eb88 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.sub32(cpu.r32(0x4826f4u32.wrapping_add(cpu.eax.wrapping_mul(4))), 0x0u32); }
  { let v: u32 = 0x4826f4u32.wrapping_add(cpu.eax.wrapping_mul(4)); cpu.esi = v; }
  if !cpu.zf { pc = 0x46ebde; continue; }
  pc = 0x46eba0; continue;
 }
 0x46eba0 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x18u32; cpu.push(v); }
  cpu.push(0x46eba8); f_0046c00f(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { pc = 0x46ebb7; continue; }
  pc = 0x46ebaf; continue;
 }
 0x46ebaf => {
  { let v = 0x11u32; cpu.push(v); }
  cpu.push(0x46ebb6); f_0046c568(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x46ebb7; continue;
 }
 0x46ebb7 => {
  { let v = 0x11u32; cpu.push(v); }
  cpu.push(0x46ebbe); f_0046eb88(cpu);
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), 0x0u32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.zf { pc = 0x46ebcf; continue; }
  pc = 0x46ebc5; continue;
 }
 0x46ebc5 => {
  let t = cpu.r32(0x4790c0u32); cpu.push(0x46ebcb); cpu.call(t);
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x46ebd5; continue;
 }
 0x46ebcf => {
  cpu.push(0x46ebd4); f_0046c09b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x46ebd5; continue;
 }
 0x46ebd5 => {
  { let v = 0x11u32; cpu.push(v); }
  cpu.push(0x46ebdc); f_0046ebe9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x46ebde; continue;
 }
 0x46ebde => {
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.push(v); }
  let t = cpu.r32(0x4790e4u32); cpu.push(0x46ebe6); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046ebe9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46ebe9); }
 let mut pc: u32 = 0x46ebe9;
 loop { match pc {
 0x46ebe9 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.r32(0x4826f4u32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.push(v); }
  let t = cpu.r32(0x4790b4u32); cpu.push(0x46ebfc); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046ebfe(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46ebfe); }
 let mut pc: u32 = 0x46ebfe;
 loop { match pc {
 0x46ebfe => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0x48a6e0u32), cpu.ebx); }
  if !cpu.zf { pc = 0x46ec1c; continue; }
  pc = 0x46ec09; continue;
 }
 0x46ec09 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x41u32); }
  if (cpu.sf != cpu.of) { pc = 0x46ec6b; continue; }
  pc = 0x46ec12; continue;
 }
 0x46ec12 => {
  { cpu.sub32(cpu.eax, 0x5au32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x46ec6b; continue; }
  pc = 0x46ec17; continue;
 }
 0x46ec17 => {
  { let v: u32 = cpu.add32(cpu.eax, 0x20u32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46ec1c => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x48ae08u32; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x479158u32); cpu.push(0x46ec2a); cpu.call(t);
  { cpu.sub32(cpu.r32(0x48ae04u32), cpu.ebx); }
  { let v: u32 = cpu.r32(0x47915cu32); cpu.edi = v; }
  if cpu.zf { pc = 0x46ec46; continue; }
  pc = 0x46ec38; continue;
 }
 0x46ec38 => {
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x46ec3b); cpu.call(t);
  { let v = 0x13u32; cpu.push(v); }
  cpu.push(0x46ec42); f_0046eb88(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x46ec46; continue;
 }
 0x46ec46 => {
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x46ec4f); f_0046ec6d(cpu);
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x46ec62; continue; }
  pc = 0x46ec58; continue;
 }
 0x46ec58 => {
  { let v = 0x13u32; cpu.push(v); }
  cpu.push(0x46ec5f); f_0046ebe9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x46ec65; continue;
 }
 0x46ec62 => {
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x46ec65); cpu.call(t);
  pc = 0x46ec65; continue;
 }
 0x46ec65 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x46ec6b; continue;
 }
 0x46ec6b => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046ec6d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46ec6d); }
 let mut pc: u32 = 0x46ec6d;
 loop { match pc {
 0x46ec6d => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { cpu.sub32(cpu.r32(0x48a6e0u32), 0x0u32); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.zf { pc = 0x46ec9a; continue; }
  pc = 0x46ec7d; continue;
 }
 0x46ec7d => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x41u32); }
  if (cpu.sf != cpu.of) { pc = 0x46ed33; continue; }
  pc = 0x46ec89; continue;
 }
 0x46ec89 => {
  { cpu.sub32(cpu.eax, 0x5au32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x46ed33; continue; }
  pc = 0x46ec92; continue;
 }
 0x46ec92 => {
  { let v: u32 = cpu.add32(cpu.eax, 0x20u32); cpu.eax = v; }
  pc = 0x46ed33; continue;
 }
 0x46ec9a => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = 0x100u32; cpu.edi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { cpu.sub32(cpu.ebx, cpu.edi); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  if (cpu.sf == cpu.of) { pc = 0x46ecce; continue; }
  pc = 0x46eca9; continue;
 }
 0x46eca9 => {
  { cpu.sub32(cpu.r32(0x482accu32), cpu.esi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x46ecbc; continue; }
  pc = 0x46ecb1; continue;
 }
 0x46ecb1 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x46ecb8); f_0046f424(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x46ecc6; continue;
 }
 0x46ecbc => {
  { let v: u32 = cpu.r32(0x4828c0u32); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & cpu.esi; cpu.eax = v; }
  pc = 0x46ecc6; continue;
 }
 0x46ecc6 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x46ecce; continue; }
  pc = 0x46ecca; continue;
 }
 0x46ecca => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  pc = 0x46ed33; continue;
 }
 0x46ecce => {
  { let v: u32 = cpu.r32(0x4828c0u32); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 8u32); cpu.eax = v; }
  { let v: u32 = (cpu.eax as u8) as u32; cpu.ecx = v; }
  { cpu.and8(cpu.r8(0x1u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(2))), 0x80u8); }
  if cpu.zf { pc = 0x46ecf2; continue; }
  pc = 0x46ece3; continue;
 }
 0x46ece3 => {
  { let v: u8 = cpu.r8(0xau32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0xau32.wrapping_add(cpu.ebp), v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x9u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x46ecfb; continue;
 }
 0x46ecf2 => {
  { let v: u8 = cpu.r8(0x9u32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0x9u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x46ecfb; continue;
 }
 0x46ecfb => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = 0x3u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x48a6e0u32); cpu.push(v); }
  cpu.push(0x46ed15); f_0046f200(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x20u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46ecca; continue; }
  pc = 0x46ed1c; continue;
 }
 0x46ed1c => {
  { cpu.sub32(cpu.eax, cpu.esi); }
  if !cpu.zf { pc = 0x46ed26; continue; }
  pc = 0x46ed20; continue;
 }
 0x46ed20 => {
  { let v: u32 = cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  pc = 0x46ed33; continue;
 }
 0x46ed26 => {
  { let v: u32 = cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  { let v: u32 = cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)) as u32; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 8u32); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.ecx); cpu.eax = v; }
  pc = 0x46ed33; continue;
 }
 0x46ed33 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046ed38(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46ed38); }
 let mut pc: u32 = 0x46ed38;
 loop { match pc {
 0x46ed38 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x12u32; cpu.push(v); }
  { let v: u32 = cpu.edi | 0xffffffffu32; cpu.edi = v; }
  cpu.push(0x46ed48); f_0046eb88(cpu);
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x48ae20u32; cpu.ebp = v; }
  pc = 0x46ed58; continue;
 }
 0x46ed58 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x46edfc; continue; }
  pc = 0x46ed63; continue;
 }
 0x46ed63 => {
  { let v: u32 = 0x480u32.wrapping_add(cpu.esi); cpu.eax = v; }
  pc = 0x46ed69; continue;
 }
 0x46ed69 => {
  { cpu.sub32(cpu.esi, cpu.eax); }
  if !cpu.cf { pc = 0x46ede1; continue; }
  pc = 0x46ed6d; continue;
 }
 0x46ed6d => {
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.esi)), 0x1u8); }
  if !cpu.zf { pc = 0x46edb7; continue; }
  pc = 0x46ed73; continue;
 }
 0x46ed73 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esi)), 0x0u32); }
  if !cpu.zf { pc = 0x46ed9c; continue; }
  pc = 0x46ed79; continue;
 }
 0x46ed79 => {
  { let v = 0x11u32; cpu.push(v); }
  cpu.push(0x46ed80); f_0046eb88(cpu);
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esi)), 0x0u32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x46ed94; continue; }
  pc = 0x46ed87; continue;
 }
 0x46ed87 => {
  { let v: u32 = 0xcu32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4790c0u32); cpu.push(0x46ed91); cpu.call(t);
  { let v: u32 = cpu.inc32(cpu.r32(0x8u32.wrapping_add(cpu.esi))); cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x46ed94; continue;
 }
 0x46ed94 => {
  { let v = 0x11u32; cpu.push(v); }
  cpu.push(0x46ed9b); f_0046ebe9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x46ed9c; continue;
 }
 0x46ed9c => {
  { let v: u32 = 0xcu32.wrapping_add(cpu.esi); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x4790e4u32); cpu.push(0x46eda6); cpu.call(t);
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.esi)), 0x1u8); }
  if cpu.zf { pc = 0x46edc4; continue; }
  pc = 0x46edac; continue;
 }
 0x46edac => {
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x4790b4u32); cpu.push(0x46edb3); cpu.call(t);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  pc = 0x46edb7; continue;
 }
 0x46edb7 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x24u32); cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x480u32); cpu.eax = v; }
  pc = 0x46ed69; continue;
 }
 0x46edc4 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) | 0xffffffffu32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.r32(0x0u32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { let v = 0x24u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.r32(0x14u32.wrapping_add(cpu.esp))); cpu.edi = v; }
  { cpu.sub32(cpu.edi, 0xffffffffu32); }
  if !cpu.zf { pc = 0x46ee4a; continue; }
  pc = 0x46eddd; continue;
 }
 0x46eddd => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  pc = 0x46ede1; continue;
 }
 0x46ede1 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)).wrapping_add(0x20u32); cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebp.wrapping_add(0x4u32); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.ebp, 0x48af20u32); }
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if (cpu.sf != cpu.of) { pc = 0x46ed58; continue; }
  pc = 0x46edfa; continue;
 }
 0x46edfa => {
  pc = 0x46ee4a; continue;
 }
 0x46edfc => {
  { let v: u32 = 0x480u32; cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x46ee07); f_0046c00f(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x46ee4a; continue; }
  pc = 0x46ee0c; continue;
 }
 0x46ee0c => {
  { let v: u32 = cpu.r32(0x48af20u32).wrapping_add(0x20u32); cpu.w32(0x48af20u32, v); }
  { let v: u32 = 0x48ae20u32.wrapping_add(cpu.ebx.wrapping_mul(4)); cpu.ecx = v; }
  { let v: u32 = 0x480u32.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x46ee22; continue;
 }
 0x46ee22 => {
  { cpu.sub32(cpu.eax, cpu.edx); }
  if !cpu.cf { pc = 0x46ee3e; continue; }
  pc = 0x46ee26; continue;
 }
 0x46ee26 => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.eax)) & 0x0u8; cpu.w8(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)) | 0xffffffffu32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)) & 0x0u32; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = 0xau8; cpu.w8(0x5u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x24u32); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.esi); cpu.edx = v; }
  pc = 0x46ee22; continue;
 }
 0x46ee3e => {
  { let v: u32 = cpu.shl32(cpu.ebx, 5u32); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x46ee49); f_0046ef98(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x46ee4a; continue;
 }
 0x46ee4a => {
  { let v = 0x12u32; cpu.push(v); }
  cpu.push(0x46ee51); f_0046ebe9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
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
pub fn f_0046ee5b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46ee5b); }
 let mut pc: u32 = 0x46ee5b;
 loop { match pc {
 0x46ee5b => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.sub32(cpu.ecx, cpu.r32(0x48af20u32)); }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.cf { pc = 0x46eebe; continue; }
  pc = 0x46ee69; continue;
 }
 0x46ee69 => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 5u32); cpu.eax = v; }
  { let v: u32 = 0x48ae20u32.wrapping_add(cpu.eax.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 2u32); cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))), 0xffffffffu32); }
  if !cpu.zf { pc = 0x46eebe; continue; }
  pc = 0x46ee88; continue;
 }
 0x46ee88 => {
  { cpu.sub32(cpu.r32(0x482404u32), 0x1u32); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  if !cpu.zf { pc = 0x46eeb4; continue; }
  pc = 0x46ee96; continue;
 }
 0x46ee96 => {
  { let v: u32 = cpu.sub32(cpu.ecx, 0x0u32); cpu.ecx = v; }
  if cpu.zf { pc = 0x46eeab; continue; }
  pc = 0x46ee9b; continue;
 }
 0x46ee9b => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if cpu.zf { pc = 0x46eea6; continue; }
  pc = 0x46ee9e; continue;
 }
 0x46ee9e => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { pc = 0x46eeb4; continue; }
  pc = 0x46eea1; continue;
 }
 0x46eea1 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0xfffffff4u32; cpu.push(v); }
  pc = 0x46eeae; continue;
 }
 0x46eea6 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0xfffffff5u32; cpu.push(v); }
  pc = 0x46eeae; continue;
 }
 0x46eeab => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0xfffffff6u32; cpu.push(v); }
  pc = 0x46eeae; continue;
 }
 0x46eeae => {
  let t = cpu.r32(0x479104u32); cpu.push(0x46eeb4); cpu.call(t);
  pc = 0x46eeb4; continue;
 }
 0x46eeb4 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x46eed4; continue;
 }
 0x46eebe => {
  cpu.push(0x46eec3); f_0046a481(cpu);
  { let v: u32 = 0x9u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x46eece); f_0046a48a(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)) & 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x46eed4; continue;
 }
 0x46eed4 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046eed7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46eed7); }
 let mut pc: u32 = 0x46eed7;
 loop { match pc {
 0x46eed7 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.sub32(cpu.ecx, cpu.r32(0x48af20u32)); }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.cf { pc = 0x46ef3d; continue; }
  pc = 0x46eee5; continue;
 }
 0x46eee5 => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 5u32); cpu.eax = v; }
  { let v: u32 = 0x48ae20u32.wrapping_add(cpu.eax.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 2u32); cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.eax)), 0x1u8); }
  if cpu.zf { pc = 0x46ef3d; continue; }
  pc = 0x46ef06; continue;
 }
 0x46ef06 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0xffffffffu32); }
  if cpu.zf { pc = 0x46ef3d; continue; }
  pc = 0x46ef0b; continue;
 }
 0x46ef0b => {
  { cpu.sub32(cpu.r32(0x482404u32), 0x1u32); }
  if !cpu.zf { pc = 0x46ef33; continue; }
  pc = 0x46ef14; continue;
 }
 0x46ef14 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.ecx, cpu.eax); cpu.ecx = v; }
  if cpu.zf { pc = 0x46ef2a; continue; }
  pc = 0x46ef1a; continue;
 }
 0x46ef1a => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if cpu.zf { pc = 0x46ef25; continue; }
  pc = 0x46ef1d; continue;
 }
 0x46ef1d => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { pc = 0x46ef33; continue; }
  pc = 0x46ef20; continue;
 }
 0x46ef20 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0xfffffff4u32; cpu.push(v); }
  pc = 0x46ef2d; continue;
 }
 0x46ef25 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0xfffffff5u32; cpu.push(v); }
  pc = 0x46ef2d; continue;
 }
 0x46ef2a => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0xfffffff6u32; cpu.push(v); }
  pc = 0x46ef2d; continue;
 }
 0x46ef2d => {
  let t = cpu.r32(0x479104u32); cpu.push(0x46ef33); cpu.call(t);
  pc = 0x46ef33; continue;
 }
 0x46ef33 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))) | 0xffffffffu32; cpu.w32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x46ef53; continue;
 }
 0x46ef3d => {
  cpu.push(0x46ef42); f_0046a481(cpu);
  { let v: u32 = 0x9u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x46ef4d); f_0046a48a(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)) & 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x46ef53; continue;
 }
 0x46ef53 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046ef56(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46ef56); }
 let mut pc: u32 = 0x46ef56;
 loop { match pc {
 0x46ef56 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x48af20u32)); }
  if !cpu.cf { pc = 0x46ef81; continue; }
  pc = 0x46ef62; continue;
 }
 0x46ef62 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x48ae20u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.ecx = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4))), 0x1u8); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  if cpu.zf { pc = 0x46ef81; continue; }
  pc = 0x46ef7e; continue;
 }
 0x46ef7e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46ef81 => {
  cpu.push(0x46ef86); f_0046a481(cpu);
  { let v: u32 = 0x9u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x46ef91); f_0046a48a(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)) & 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046ef98(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46ef98); }
 let mut pc: u32 = 0x46ef98;
 loop { match pc {
 0x46ef98 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x48ae20u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.esi = v; }
  { let v: u32 = 0x48ae20u32.wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.ebx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.edi = v; }
  { let v: u32 = cpu.shl32(cpu.edi, 2u32); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.edi); cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esi)), 0x0u32); }
  if !cpu.zf { pc = 0x46efe6; continue; }
  pc = 0x46efc3; continue;
 }
 0x46efc3 => {
  { let v = 0x11u32; cpu.push(v); }
  cpu.push(0x46efca); f_0046eb88(cpu);
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esi)), 0x0u32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x46efde; continue; }
  pc = 0x46efd1; continue;
 }
 0x46efd1 => {
  { let v: u32 = 0xcu32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4790c0u32); cpu.push(0x46efdb); cpu.call(t);
  { let v: u32 = cpu.inc32(cpu.r32(0x8u32.wrapping_add(cpu.esi))); cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x46efde; continue;
 }
 0x46efde => {
  { let v = 0x11u32; cpu.push(v); }
  cpu.push(0x46efe5); f_0046ebe9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x46efe6; continue;
 }
 0x46efe6 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.eax).wrapping_add(cpu.edi.wrapping_mul(1)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4790e4u32); cpu.push(0x46eff3); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046eff7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46eff7); }
 let mut pc: u32 = 0x46eff7;
 loop { match pc {
 0x46eff7 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x48ae20u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4790b4u32); cpu.push(0x46f018); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046f019(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46f019); }
 let mut pc: u32 = 0x46f019;
 loop { match pc {
 0x46f019 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x24u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx.wrapping_sub(0x76cu32); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0x46u32); }
  if (cpu.sf != cpu.of) { pc = 0x46f0d5; continue; }
  pc = 0x46f032; continue;
 }
 0x46f032 => {
  { cpu.sub32(cpu.ebx, 0x8au32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x46f0d5; continue; }
  pc = 0x46f03e; continue;
 }
 0x46f03e => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x483134u32.wrapping_add(cpu.edi.wrapping_mul(4))); cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.esi = v; }
  { cpu.and8((cpu.ebx as u8), 0x3u8); }
  if !cpu.zf { pc = 0x46f058; continue; }
  pc = 0x46f052; continue;
 }
 0x46f052 => {
  { cpu.sub32(cpu.edi, 0x2u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x46f058; continue; }
  pc = 0x46f057; continue;
 }
 0x46f057 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x46f058; continue;
 }
 0x46f058 => {
  cpu.push(0x46f05d); f_0047506a(cpu);
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.ebx); cpu.ecx = v; }
  { let v: u32 = cpu.imul2_32(cpu.eax, 0x16du32); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = cpu.imul2_32(cpu.ecx, 0x3cu32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.r32(0x18u32.wrapping_add(cpu.ebp))); cpu.ecx = v; }
  { let v: u32 = cpu.imul2_32(cpu.ecx, 0x3cu32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.r32(0x483050u32)); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.r32(0x20u32.wrapping_add(cpu.ebp)), 0x1u32); }
  { let v: u32 = cpu.edi; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = 0x7c558180u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x46f0cb; continue; }
  pc = 0x46f0ab; continue;
 }
 0x46f0ab => {
  { cpu.sub32(cpu.r32(0x20u32.wrapping_add(cpu.ebp)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x46f0d1; continue; }
  pc = 0x46f0b1; continue;
 }
 0x46f0b1 => {
  { cpu.sub32(cpu.r32(0x483054u32), 0x0u32); }
  if cpu.zf { pc = 0x46f0d1; continue; }
  pc = 0x46f0ba; continue;
 }
 0x46f0ba => {
  { let v: u32 = 0xffffffdcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46f0c3); f_0047531f(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46f0d1; continue; }
  pc = 0x46f0cb; continue;
 }
 0x46f0cb => {
  { let v: u32 = cpu.add32(cpu.ecx, cpu.r32(0x483058u32)); cpu.ecx = v; }
  pc = 0x46f0d1; continue;
 }
 0x46f0d1 => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  pc = 0x46f0d8; continue;
 }
 0x46f0d5 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x46f0d8; continue;
 }
 0x46f0d8 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046f0db(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46f0db); }
 let mut pc: u32 = 0x46f0db;
 loop { match pc {
 0x46f0db => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = 0x1004u32; cpu.eax = v; }
  cpu.push(0x46f0e8); f_0046afc0(cpu);
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x46f0f7); f_0046d45d(cpu);
  { let v: u32 = cpu.ebx | 0xffffffffu32; cpu.ebx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x46f1fa; continue; }
  pc = 0x46f108; continue;
 }
 0x46f108 => {
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x46f113); f_0046d45d(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x46f1fa; continue; }
  pc = 0x46f11e; continue;
 }
 0x46f11e => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x46f19d; continue; }
  pc = 0x46f128; continue;
 }
 0x46f128 => {
  { let v: u32 = 0x1000u32; cpu.ebx = v; }
  { let v: u32 = 0xffffeffcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46f13b); f_00474580(cpu);
  { let v = 0x8000u32; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x46f148); f_0046d68c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x46f14e; continue;
 }
 0x46f14e => {
  { cpu.sub32(cpu.edi, cpu.ebx); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  if (cpu.sf == cpu.of) { pc = 0x46f156; continue; }
  pc = 0x46f154; continue;
 }
 0x46f154 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x46f156; continue;
 }
 0x46f156 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffeffcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x46f166); f_0046d02f(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x46f176; continue; }
  pc = 0x46f16e; continue;
 }
 0x46f16e => {
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x46f18e; continue; }
  pc = 0x46f174; continue;
 }
 0x46f174 => {
  pc = 0x46f14e; continue;
 }
 0x46f176 => {
  cpu.push(0x46f17b); f_0046a48a(cpu);
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x5u32); }
  if !cpu.zf { pc = 0x46f18b; continue; }
  pc = 0x46f180; continue;
 }
 0x46f180 => {
  cpu.push(0x46f185); f_0046a481(cpu);
  { let v: u32 = 0xdu32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x46f18b; continue;
 }
 0x46f18b => {
  { let v: u32 = cpu.esi | 0xffffffffu32; cpu.esi = v; }
  pc = 0x46f18e; continue;
 }
 0x46f18e => {
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x46f199); f_0046d68c(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x46f1e5; continue;
 }
 0x46f19d => {
  if (cpu.sf == cpu.of) { pc = 0x46f1e5; continue; }
  pc = 0x46f19f; continue;
 }
 0x46f19f => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x46f1ac); f_0046d45d(cpu);
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x46f1b4); f_0046ef56(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x479180u32); cpu.push(0x46f1be); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.neg32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.sbb32(cpu.esi, cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.neg32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if !cpu.zf { pc = 0x46f1e5; continue; }
  pc = 0x46f1cb; continue;
 }
 0x46f1cb => {
  cpu.push(0x46f1d0); f_0046a481(cpu);
  { let v: u32 = 0xdu32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  let t = cpu.r32(0x479070u32); cpu.push(0x46f1dc); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  cpu.push(0x46f1e3); f_0046a48a(cpu);
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x46f1e5; continue;
 }
 0x46f1e5 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x46f1f2); f_0046d45d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x46f1fc; continue;
 }
 0x46f1fa => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  pc = 0x46f1fc; continue;
 }
 0x46f1fc => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046f200(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46f200); }
 let mut pc: u32 = 0x46f200;
 loop { match pc {
 0x46f200 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x47bde0u32; cpu.push(v); }
  { let v = 0x46c83cu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x1cu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.r32(0x48a708u32), cpu.edi); }
  if !cpu.zf { pc = 0x46f276; continue; }
  pc = 0x46f230; continue;
 }
 0x46f230 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x47bdd8u32; cpu.push(v); }
  { let v: u32 = 0x100u32; cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0x47918cu32); cpu.push(0x46f248); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46f254; continue; }
  pc = 0x46f24c; continue;
 }
 0x46f24c => {
  { let v: u32 = cpu.ebx; cpu.w32(0x48a708u32, v); }
  pc = 0x46f276; continue;
 }
 0x46f254 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x47bdd4u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0x479188u32); cpu.push(0x46f264); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46f38e; continue; }
  pc = 0x46f26c; continue;
 }
 0x46f26c => {
  { let v: u32 = 0x2u32; cpu.w32(0x48a708u32, v); }
  pc = 0x46f276; continue;
 }
 0x46f276 => {
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.ebp)), cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x46f28b; continue; }
  pc = 0x46f27b; continue;
 }
 0x46f27b => {
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x46f286); f_00476cff(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  pc = 0x46f28b; continue;
 }
 0x46f28b => {
  { let v: u32 = cpu.r32(0x48a708u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x46f2b2; continue; }
  pc = 0x46f295; continue;
 }
 0x46f295 => {
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x479188u32); cpu.push(0x46f2ad); cpu.call(t);
  pc = 0x46f390; continue;
 }
 0x46f2b2 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x46f38e; continue; }
  pc = 0x46f2bb; continue;
 }
 0x46f2bb => {
  { cpu.sub32(cpu.r32(0x20u32.wrapping_add(cpu.ebp)), cpu.edi); }
  if !cpu.zf { pc = 0x46f2c8; continue; }
  pc = 0x46f2c0; continue;
 }
 0x46f2c0 => {
  { let v: u32 = cpu.r32(0x48a6f0u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.ebp), v); }
  pc = 0x46f2c8; continue;
 }
 0x46f2c8 => {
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
  let t = cpu.r32(0x479184u32); cpu.push(0x46f2e5); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if cpu.zf { pc = 0x46f38e; continue; }
  pc = 0x46f2f2; continue;
 }
 0x46f2f2 => {
  { let v: u32 = cpu.edi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.ebx.wrapping_mul(1)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x3u32); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) & 0xfcu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.push(0x46f302); f_0046afc0(cpu);
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x46f323; continue;
 }
 0x46f323 => {
  { cpu.sub32(cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)), cpu.edi); }
  if cpu.zf { pc = 0x46f38e; continue; }
  pc = 0x46f328; continue;
 }
 0x46f328 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x479184u32); cpu.push(0x46f33d); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46f38e; continue; }
  pc = 0x46f341; continue;
 }
 0x46f341 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x47918cu32); cpu.push(0x46f353); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.esi, cpu.edi); }
  if cpu.zf { pc = 0x46f38e; continue; }
  pc = 0x46f35c; continue;
 }
 0x46f35c => {
  { cpu.and8(cpu.r8(0xdu32.wrapping_add(cpu.ebp)), 0x4u8); }
  if cpu.zf { pc = 0x46f3a2; continue; }
  pc = 0x46f362; continue;
 }
 0x46f362 => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.ebp)), cpu.edi); }
  if cpu.zf { pc = 0x46f41d; continue; }
  pc = 0x46f36b; continue;
 }
 0x46f36b => {
  { cpu.sub32(cpu.esi, cpu.r32(0x1cu32.wrapping_add(cpu.ebp))); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x46f38e; continue; }
  pc = 0x46f370; continue;
 }
 0x46f370 => {
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x47918cu32); cpu.push(0x46f386); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x46f41d; continue; }
  pc = 0x46f38e; continue;
 }
 0x46f38e => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x46f390; continue;
 }
 0x46f390 => {
  { let v: u32 = 0xffffffc8u32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46f3a2 => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x3u32); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) & 0xfcu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.push(0x46f3b6); f_0046afc0(cpu);
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esp; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x46f3d6; continue;
 }
 0x46f3d6 => {
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if cpu.zf { pc = 0x46f38e; continue; }
  pc = 0x46f3da; continue;
 }
 0x46f3da => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x47918cu32); cpu.push(0x46f3ee); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46f38e; continue; }
  pc = 0x46f3f2; continue;
 }
 0x46f3f2 => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.ebp)), cpu.edi); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.zf { pc = 0x46f3fd; continue; }
  pc = 0x46f3f9; continue;
 }
 0x46f3f9 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  pc = 0x46f403; continue;
 }
 0x46f3fd => {
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  pc = 0x46f403; continue;
 }
 0x46f403 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x220u32; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x479154u32); cpu.push(0x46f413); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.edi); }
  if cpu.zf { pc = 0x46f38e; continue; }
  pc = 0x46f41d; continue;
 }
 0x46f41d => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x46f390; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046f310(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46f310); }
 let mut pc: u32 = 0x46f310;
 loop { match pc {
 0x46f310 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046f314(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46f314); }
 let mut pc: u32 = 0x46f314;
 loop { match pc {
 0x46f314 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.esp = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)), cpu.edi); }
  if cpu.zf { pc = 0x46f38e; continue; }
  pc = 0x46f328; continue;
 }
 0x46f328 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x479184u32); cpu.push(0x46f33d); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46f38e; continue; }
  pc = 0x46f341; continue;
 }
 0x46f341 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x47918cu32); cpu.push(0x46f353); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.esi, cpu.edi); }
  if cpu.zf { pc = 0x46f38e; continue; }
  pc = 0x46f35c; continue;
 }
 0x46f35c => {
  { cpu.and8(cpu.r8(0xdu32.wrapping_add(cpu.ebp)), 0x4u8); }
  if cpu.zf { pc = 0x46f3a2; continue; }
  pc = 0x46f362; continue;
 }
 0x46f362 => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.ebp)), cpu.edi); }
  if cpu.zf { pc = 0x46f41d; continue; }
  pc = 0x46f36b; continue;
 }
 0x46f36b => {
  { cpu.sub32(cpu.esi, cpu.r32(0x1cu32.wrapping_add(cpu.ebp))); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x46f38e; continue; }
  pc = 0x46f370; continue;
 }
 0x46f370 => {
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x47918cu32); cpu.push(0x46f386); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x46f41d; continue; }
  pc = 0x46f38e; continue;
 }
 0x46f38e => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x46f390; continue;
 }
 0x46f390 => {
  { let v: u32 = 0xffffffc8u32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46f3a2 => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x3u32); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) & 0xfcu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.push(0x46f3b6); f_0046afc0(cpu);
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esp; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x46f3d6; continue;
 }
 0x46f3d6 => {
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if cpu.zf { pc = 0x46f38e; continue; }
  pc = 0x46f3da; continue;
 }
 0x46f3da => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x47918cu32); cpu.push(0x46f3ee); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46f38e; continue; }
  pc = 0x46f3f2; continue;
 }
 0x46f3f2 => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.ebp)), cpu.edi); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.zf { pc = 0x46f3fd; continue; }
  pc = 0x46f3f9; continue;
 }
 0x46f3f9 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  pc = 0x46f403; continue;
 }
 0x46f3fd => {
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  pc = 0x46f403; continue;
 }
 0x46f403 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x220u32; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x479154u32); cpu.push(0x46f413); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.edi); }
  if cpu.zf { pc = 0x46f38e; continue; }
  pc = 0x46f41d; continue;
 }
 0x46f41d => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x46f390; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046f3c4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46f3c4); }
 let mut pc: u32 = 0x46f3c4;
 loop { match pc {
 0x46f3c4 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046f3c8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46f3c8); }
 let mut pc: u32 = 0x46f3c8;
 loop { match pc {
 0x46f38e => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x46f390; continue;
 }
 0x46f390 => {
  { let v: u32 = 0xffffffc8u32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46f3c8 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.esp = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if cpu.zf { pc = 0x46f38e; continue; }
  pc = 0x46f3da; continue;
 }
 0x46f3da => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x47918cu32); cpu.push(0x46f3ee); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46f38e; continue; }
  pc = 0x46f3f2; continue;
 }
 0x46f3f2 => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.ebp)), cpu.edi); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.zf { pc = 0x46f3fd; continue; }
  pc = 0x46f3f9; continue;
 }
 0x46f3f9 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  pc = 0x46f403; continue;
 }
 0x46f3fd => {
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  pc = 0x46f403; continue;
 }
 0x46f403 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x220u32; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x479154u32); cpu.push(0x46f413); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.edi); }
  if cpu.zf { pc = 0x46f38e; continue; }
  pc = 0x46f41d; continue;
 }
 0x46f41d => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x46f390; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046f424(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46f424); }
 let mut pc: u32 = 0x46f424;
 loop { match pc {
 0x46f424 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x100u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x46f442; continue; }
  pc = 0x46f436; continue;
 }
 0x46f436 => {
  { let v: u32 = cpu.r32(0x4828c0u32); cpu.ecx = v; }
  { let v: u32 = cpu.r16(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))) as u32; cpu.eax = v; }
  pc = 0x46f494; continue;
 }
 0x46f442 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4828c0u32); cpu.esi = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 8u32); cpu.ecx = v; }
  { let v: u32 = (cpu.ecx as u8) as u32; cpu.edx = v; }
  { cpu.and8(cpu.r8(0x1u32.wrapping_add(cpu.esi).wrapping_add(cpu.edx.wrapping_mul(2))), 0x80u8); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  if cpu.zf { pc = 0x46f467; continue; }
  pc = 0x46f459; continue;
 }
 0x46f459 => {
  { let v: u8 = cpu.r8(0xfffffffeu32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0xfffffffeu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xfffffffdu32.wrapping_add(cpu.ebp), v); }
  { let v = 0x2u32; cpu.push(v); }
  pc = 0x46f470; continue;
 }
 0x46f467 => {
  { let v: u8 = cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0xfffffffdu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = 0x1u32; cpu.push(v); }
  pc = 0x46f470; continue;
 }
 0x46f470 => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = 0xau32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x46f487); f_0047562c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x1cu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x46f490; continue; }
  pc = 0x46f48e; continue;
 }
 0x46f48e => {
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46f490 => {
  { let v: u32 = cpu.r16(0xau32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  pc = 0x46f494; continue;
 }
 0x46f494 => {
  { let v: u32 = cpu.and32(cpu.eax, cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046f499(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46f499); }
 let mut pc: u32 = 0x46f499;
 loop { match pc {
 0x46f499 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and8((cpu.eax as u8), 0x83u8); }
  if cpu.zf { pc = 0x46f4c2; continue; }
  pc = 0x46f4a5; continue;
 }
 0x46f4a5 => {
  { cpu.and8((cpu.eax as u8), 0x8u8); }
  if cpu.zf { pc = 0x46f4c2; continue; }
  pc = 0x46f4a9; continue;
 }
 0x46f4a9 => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x46f4b1); f_0046c09b(cpu);
  { let v: u16 = cpu.r16(0xcu32.wrapping_add(cpu.esi)) & 0xfbf7u16; cpu.w16(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  pc = 0x46f4c2; continue;
 }
 0x46f4c2 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046f4c4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46f4c4); }
 let mut pc: u32 = 0x46f4c4;
 loop { match pc {
 0x46f4c4 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and8((cpu.eax as u8), 0x83u8); }
  if cpu.zf { pc = 0x46f59b; continue; }
  pc = 0x46f4d4; continue;
 }
 0x46f4d4 => {
  { cpu.and8((cpu.eax as u8), 0x40u8); }
  if !cpu.zf { pc = 0x46f59b; continue; }
  pc = 0x46f4dc; continue;
 }
 0x46f4dc => {
  { cpu.and8((cpu.eax as u8), 0x2u8); }
  if cpu.zf { pc = 0x46f4ea; continue; }
  pc = 0x46f4e0; continue;
 }
 0x46f4e0 => {
  { let v: u8 = (cpu.eax as u8) | 0x20u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x46f59b; continue;
 }
 0x46f4ea => {
  { let v: u8 = (cpu.eax as u8) | 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and16((cpu.eax as u16), 0x10cu16); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  if !cpu.zf { pc = 0x46f4fe; continue; }
  pc = 0x46f4f5; continue;
 }
 0x46f4f5 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x46f4fb); f_00475775(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x46f503; continue;
 }
 0x46f4fe => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x46f503; continue;
 }
 0x46f503 => {
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x46f511); f_0046d1ba(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46f58a; continue; }
  pc = 0x46f51b; continue;
 }
 0x46f51b => {
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x46f58a; continue; }
  pc = 0x46f520; continue;
 }
 0x46f520 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { cpu.and8((cpu.edx as u8), 0x82u8); }
  if !cpu.zf { pc = 0x46f55f; continue; }
  pc = 0x46f528; continue;
 }
 0x46f528 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.sub32(cpu.ecx, 0xffffffffu32); }
  if cpu.zf { pc = 0x46f548; continue; }
  pc = 0x46f531; continue;
 }
 0x46f531 => {
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.sar32(cpu.edi, 5u32); cpu.edi = v; }
  { let v: u32 = cpu.ecx & 0x1fu32; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x48ae20u32.wrapping_add(cpu.edi.wrapping_mul(4))); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edi = v; }
  pc = 0x46f54d; continue;
 }
 0x46f548 => {
  { let v: u32 = 0x4826a0u32; cpu.edi = v; }
  pc = 0x46f54d; continue;
 }
 0x46f54d => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u8 = (cpu.ecx as u8) & 0x82u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), 0x82u8); }
  if !cpu.zf { pc = 0x46f55f; continue; }
  pc = 0x46f559; continue;
 }
 0x46f559 => {
  { let v: u8 = ((cpu.edx >> 8) as u8) | 0x20u8; cpu.edx = (cpu.edx & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x46f55f; continue;
 }
 0x46f55f => {
  { cpu.sub32(cpu.r32(0x18u32.wrapping_add(cpu.esi)), 0x200u32); }
  if !cpu.zf { pc = 0x46f57c; continue; }
  pc = 0x46f568; continue;
 }
 0x46f568 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.and8((cpu.ecx as u8), 0x8u8); }
  if cpu.zf { pc = 0x46f57c; continue; }
  pc = 0x46f570; continue;
 }
 0x46f570 => {
  { cpu.and8(((cpu.ecx >> 8) as u8), 0x4u8); }
  if !cpu.zf { pc = 0x46f57c; continue; }
  pc = 0x46f575; continue;
 }
 0x46f575 => {
  { let v: u32 = 0x1000u32; cpu.w32(0x18u32.wrapping_add(cpu.esi), v); }
  pc = 0x46f57c; continue;
 }
 0x46f57c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)) as u32; cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46f58a => {
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x10u32; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x10u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)) | cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)) & 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  pc = 0x46f59b; continue;
 }
 0x46f59b => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046f5a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46f5a0); }
 let mut pc: u32 = 0x46f5a0;
 loop { match pc {
 0x46f5a0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x48a958u32); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0x61u8); }
  if cpu.zf { pc = 0x46f5d9; continue; }
  pc = 0x46f5bf; continue;
 }
 0x46f5bf => {
  { cpu.sub8((cpu.eax as u8), 0x72u8); }
  if cpu.zf { pc = 0x46f5d2; continue; }
  pc = 0x46f5c3; continue;
 }
 0x46f5c3 => {
  { cpu.sub8((cpu.eax as u8), 0x77u8); }
  if !cpu.zf { pc = 0x46f6ed; continue; }
  pc = 0x46f5cb; continue;
 }
 0x46f5cb => {
  { let v: u32 = 0x301u32; cpu.ecx = v; }
  pc = 0x46f5de; continue;
 }
 0x46f5d2 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.esi | 0x1u32; cpu.esi = v; }
  pc = 0x46f5e1; continue;
 }
 0x46f5d9 => {
  { let v: u32 = 0x109u32; cpu.ecx = v; }
  pc = 0x46f5de; continue;
 }
 0x46f5de => {
  { let v: u32 = cpu.esi | 0x2u32; cpu.esi = v; }
  pc = 0x46f5e1; continue;
 }
 0x46f5e1 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  pc = 0x46f5e4; continue;
 }
 0x46f5e4 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.edi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub8((cpu.eax as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x46f6d3; continue; }
  pc = 0x46f5f0; continue;
 }
 0x46f5f0 => {
  { cpu.sub32(cpu.edx, cpu.ebx); }
  if cpu.zf { pc = 0x46f6d3; continue; }
  pc = 0x46f5f8; continue;
 }
 0x46f5f8 => {
  { let v: u32 = (cpu.eax as u8) as i8 as i32 as u32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x54u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x46f672; continue; }
  pc = 0x46f600; continue;
 }
 0x46f600 => {
  if cpu.zf { pc = 0x46f662; continue; }
  pc = 0x46f602; continue;
 }
 0x46f602 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x2bu32); cpu.eax = v; }
  if cpu.zf { pc = 0x46f64c; continue; }
  pc = 0x46f607; continue;
 }
 0x46f607 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x19u32); cpu.eax = v; }
  if cpu.zf { pc = 0x46f642; continue; }
  pc = 0x46f60c; continue;
 }
 0x46f60c => {
  { let v: u32 = cpu.sub32(cpu.eax, 0xeu32); cpu.eax = v; }
  if cpu.zf { pc = 0x46f62d; continue; }
  pc = 0x46f611; continue;
 }
 0x46f611 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x46f6c4; continue; }
  pc = 0x46f618; continue;
 }
 0x46f618 => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), cpu.ebx); }
  if !cpu.zf { pc = 0x46f6c4; continue; }
  pc = 0x46f621; continue;
 }
 0x46f621 => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx | 0x20u32; cpu.ecx = v; }
  pc = 0x46f5e4; continue;
 }
 0x46f62d => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), cpu.ebx); }
  if !cpu.zf { pc = 0x46f6c4; continue; }
  pc = 0x46f636; continue;
 }
 0x46f636 => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx | 0x10u32; cpu.ecx = v; }
  pc = 0x46f5e4; continue;
 }
 0x46f642 => {
  { cpu.and8((cpu.ecx as u8), 0x40u8); }
  if !cpu.zf { pc = 0x46f6c4; continue; }
  pc = 0x46f647; continue;
 }
 0x46f647 => {
  { let v: u32 = cpu.ecx | 0x40u32; cpu.ecx = v; }
  pc = 0x46f5e4; continue;
 }
 0x46f64c => {
  { cpu.and8((cpu.ecx as u8), 0x2u8); }
  if !cpu.zf { pc = 0x46f6c4; continue; }
  pc = 0x46f651; continue;
 }
 0x46f651 => {
  { let v: u32 = cpu.ecx & 0xfffffffeu32; cpu.ecx = v; }
  { let v: u32 = cpu.esi & 0xfffffffcu32; cpu.esi = v; }
  { let v: u32 = cpu.ecx | 0x2u32; cpu.ecx = v; }
  { let v: u32 = cpu.esi | 0x80u32; cpu.esi = v; }
  pc = 0x46f5e4; continue;
 }
 0x46f662 => {
  { let v: u32 = 0x1000u32; cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.ecx); }
  if !cpu.zf { pc = 0x46f6c4; continue; }
  pc = 0x46f66b; continue;
 }
 0x46f66b => {
  { let v: u32 = cpu.ecx | cpu.eax; cpu.ecx = v; }
  pc = 0x46f5e4; continue;
 }
 0x46f672 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x62u32); cpu.eax = v; }
  if cpu.zf { pc = 0x46f6bf; continue; }
  pc = 0x46f677; continue;
 }
 0x46f677 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x46f6a8; continue; }
  pc = 0x46f67a; continue;
 }
 0x46f67a => {
  { let v: u32 = cpu.sub32(cpu.eax, 0xbu32); cpu.eax = v; }
  if cpu.zf { pc = 0x46f691; continue; }
  pc = 0x46f67f; continue;
 }
 0x46f67f => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x6u32); cpu.eax = v; }
  if !cpu.zf { pc = 0x46f6c4; continue; }
  pc = 0x46f684; continue;
 }
 0x46f684 => {
  { cpu.and8(((cpu.ecx >> 8) as u8), 0xc0u8); }
  if !cpu.zf { pc = 0x46f6c4; continue; }
  pc = 0x46f689; continue;
 }
 0x46f689 => {
  { let v: u8 = ((cpu.ecx >> 8) as u8) | 0x40u8; cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  pc = 0x46f5e4; continue;
 }
 0x46f691 => {
  { cpu.sub32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)), cpu.ebx); }
  if !cpu.zf { pc = 0x46f6c4; continue; }
  pc = 0x46f696; continue;
 }
 0x46f696 => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi & 0xffffbfffu32; cpu.esi = v; }
  pc = 0x46f5e4; continue;
 }
 0x46f6a8 => {
  { cpu.sub32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)), cpu.ebx); }
  if !cpu.zf { pc = 0x46f6c4; continue; }
  pc = 0x46f6ad; continue;
 }
 0x46f6ad => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi | 0x4000u32; cpu.esi = v; }
  pc = 0x46f5e4; continue;
 }
 0x46f6bf => {
  { cpu.and8(((cpu.ecx >> 8) as u8), 0xc0u8); }
  if cpu.zf { pc = 0x46f6cb; continue; }
  pc = 0x46f6c4; continue;
 }
 0x46f6c4 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  pc = 0x46f5e4; continue;
 }
 0x46f6cb => {
  { let v: u8 = ((cpu.ecx >> 8) as u8) | 0x80u8; cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  pc = 0x46f5e4; continue;
 }
 0x46f6d3 => {
  { let v = 0x1a4u32; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x46f6e4); f_0046a8a1(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if (cpu.sf == cpu.of) { pc = 0x46f6f1; continue; }
  pc = 0x46f6ed; continue;
 }
 0x46f6ed => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x46f70b; continue;
 }
 0x46f6f1 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x48a674u32)); cpu.w32(0x48a674u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x1cu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.eax), v); }
  pc = 0x46f70b; continue;
 }
 0x46f70b => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046f710(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46f710); }
 let mut pc: u32 = 0x46f710;
 loop { match pc {
 0x46f710 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  cpu.push(0x46f71e); f_0046eb88(cpu);
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x48bf40u32), cpu.ebx); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x46f7ca; continue; }
  pc = 0x46f72d; continue;
 }
 0x46f72d => {
  { let v: u32 = cpu.r32(0x48af24u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x46f770; continue; }
  pc = 0x46f739; continue;
 }
 0x46f739 => {
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.eax)), 0x83u8); }
  if !cpu.zf { pc = 0x46f760; continue; }
  pc = 0x46f73f; continue;
 }
 0x46f73f => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x46f746); f_0046cb1f(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x48af24u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.eax = v; }
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.eax)), 0x83u8); }
  if cpu.zf { pc = 0x46f76b; continue; }
  pc = 0x46f757; continue;
 }
 0x46f757 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x46f75e); f_0046cb71(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x46f760; continue;
 }
 0x46f760 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.r32(0x48bf40u32)); }
  if (cpu.sf != cpu.of) { pc = 0x46f72d; continue; }
  pc = 0x46f769; continue;
 }
 0x46f769 => {
  pc = 0x46f7ca; continue;
 }
 0x46f76b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.edi = v; }
  pc = 0x46f7b4; continue;
 }
 0x46f770 => {
  { let v = 0x38u32; cpu.push(v); }
  { let v: u32 = cpu.shl32(cpu.esi, 2u32); cpu.esi = v; }
  cpu.push(0x46f77a); f_0046c00f(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x48af24u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x48af24u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x46f7ca; continue; }
  pc = 0x46f790; continue;
 }
 0x46f790 => {
  { let v: u32 = cpu.eax.wrapping_add(0x20u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4790c0u32); cpu.push(0x46f79a); cpu.call(t);
  { let v: u32 = cpu.r32(0x48af24u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x20u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4790e4u32); cpu.push(0x46f7ac); cpu.call(t);
  { let v: u32 = cpu.r32(0x48af24u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.edi = v; }
  pc = 0x46f7b4; continue;
 }
 0x46f7b4 => {
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x46f7ca; continue; }
  pc = 0x46f7b8; continue;
 }
 0x46f7b8 => {
  { let v: u32 = cpu.or32(cpu.r32(0x10u32.wrapping_add(cpu.edi)), 0xffffffffu32); cpu.w32(0x10u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x1cu32.wrapping_add(cpu.edi), v); }
  pc = 0x46f7ca; continue;
 }
 0x46f7ca => {
  { let v = 0x2u32; cpu.push(v); }
  cpu.push(0x46f7d1); f_0046ebe9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046f847(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46f847); }
 let mut pc: u32 = 0x46f847;
 loop { match pc {
 0x46f847 => {
  { cpu.sub8(cpu.r8(0xeu32.wrapping_add(cpu.edx)), 0x5u8); }
  if !cpu.zf { pc = 0x46f85e; continue; }
  pc = 0x46f84d; continue;
 }
 0x46f84d => {
  { let v: u16 = cpu.r16(0xffffff5cu32.wrapping_add(cpu.ebp)); cpu.ebx = (cpu.ebx & 0xffff0000) | v as u32; }
  { let v: u8 = ((cpu.ebx >> 8) as u8) | 0x2u8; cpu.ebx = (cpu.ebx & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u8 = ((cpu.ebx >> 8) as u8) & 0xfeu8; cpu.ebx = (cpu.ebx & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u8 = 0x3fu8; cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  pc = 0x46f862; continue;
 }
 0x46f85e => {
  { let v: u16 = 0x133fu16; cpu.ebx = (cpu.ebx & 0xffff0000) | v as u32; }
  pc = 0x46f862; continue;
 }
 0x46f862 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xffffff5eu32.wrapping_add(cpu.ebp), v); }
  { cpu.fpu_control = cpu.r16(0xffffff5eu32.wrapping_add(cpu.ebp)); }
  { let v: u32 = 0x482afcu32; cpu.ebx = v; }
  { cpu.fxam(); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffff6cu32.wrapping_add(cpu.ebp), v); }
  {  }
  { let v = cpu.fstatus(); cpu.w16(0xffffff60u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0x0u8; cpu.w8(0xffffff70u32.wrapping_add(cpu.ebp), v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v: u8 = cpu.r8(0xffffff61u32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.fxam(); }
  {  }
  { let v = cpu.fstatus(); cpu.w16(0xffffff60u32.wrapping_add(cpu.ebp), v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v: u8 = cpu.r8(0xffffff61u32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u8 = cpu.shl8(((cpu.ecx >> 8) as u8), 1u32); cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u8 = cpu.sar8(((cpu.ecx >> 8) as u8), 1u32); cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u8 = cpu.rol8(((cpu.ecx >> 8) as u8), 1u32); cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u8 = ((cpu.ecx >> 8) as u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8) & 0xfu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let at = cpu.ebx.wrapping_add(cpu.eax & 0xff); cpu.eax = (cpu.eax & 0xffffff00) | cpu.r8(at) as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u8 = cpu.shl8((cpu.ecx as u8), 1u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.sar8((cpu.ecx as u8), 1u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.rol8((cpu.ecx as u8), 1u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8) & 0xfu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let at = cpu.ebx.wrapping_add(cpu.eax & 0xff); cpu.eax = (cpu.eax & 0xffffff00) | cpu.r8(at) as u32; }
  { let v: u8 = cpu.shl8(((cpu.eax >> 8) as u8), 1u32); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u8 = cpu.shl8(((cpu.eax >> 8) as u8), 1u32); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u8 = (cpu.eax as u8) | ((cpu.eax >> 8) as u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = (cpu.eax as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.ecx & 0x404u32; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(cpu.eax); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.ebx, 0x10u32); cpu.ebx = v; }
  pc = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046f8e4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46f8e4); }
 let mut pc: u32 = 0x46f8e4;
 loop { match pc {
 0x46f8e4 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { cpu.fpush(0.0); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046f91d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46f91d); }
 let mut pc: u32 = 0x46f91d;
 loop { match pc {
 0x46f91d => {
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0); cpu.wf80(0xffffff62u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf80(0xffffff62u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { cpu.and8(cpu.r8(0xffffff69u32.wrapping_add(cpu.ebp)), 0x40u8); }
  if cpu.zf { pc = 0x46f93d; continue; }
  pc = 0x46f934; continue;
 }
 0x46f934 => {
  { let v: u8 = 0x7u8; cpu.w8(0xffffff70u32.wrapping_add(cpu.ebp), v); }
  pc = 0x46f944; continue;
 }
 0x46f93d => {
  { let v: u8 = 0x1u8; cpu.w8(0xffffff70u32.wrapping_add(cpu.ebp), v); }
  pc = 0x46f944; continue;
 }
 0x46f944 => {
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046f947(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46f947); }
 let mut pc: u32 = 0x46f947;
 loop { match pc {
 0x46f947 => {
  { let v = cpu.st(0); cpu.wf80(0xffffff62u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf80(0xffffff62u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { cpu.and8(cpu.r8(0xffffff69u32.wrapping_add(cpu.ebp)), 0x40u8); }
  if cpu.zf { pc = 0x46f97c; continue; }
  pc = 0x46f95c; continue;
 }
 0x46f95c => {
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0); cpu.wf80(0xffffff62u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf80(0xffffff62u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { cpu.and8(cpu.r8(0xffffff69u32.wrapping_add(cpu.ebp)), 0x40u8); }
  if cpu.zf { pc = 0x46f97c; continue; }
  pc = 0x46f973; continue;
 }
 0x46f973 => {
  { let v: u8 = 0x7u8; cpu.w8(0xffffff70u32.wrapping_add(cpu.ebp), v); }
  pc = 0x46f983; continue;
 }
 0x46f97c => {
  { let v: u8 = 0x1u8; cpu.w8(0xffffff70u32.wrapping_add(cpu.ebp), v); }
  pc = 0x46f983; continue;
 }
 0x46f983 => {
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046f986(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46f986); }
 let mut pc: u32 = 0x46f986;
 loop { match pc {
 0x46f986 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf80(0x482ae0u32); cpu.fpush(v); }
  { cpu.sub8(cpu.r8(0xffffff70u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x46f9a0; continue; }
  pc = 0x46f999; continue;
 }
 0x46f999 => {
  { let v: u8 = 0x1u8; cpu.w8(0xffffff70u32.wrapping_add(cpu.ebp), v); }
  pc = 0x46f9a0; continue;
 }
 0x46f9a0 => {
  { let v: u8 = cpu.or8((cpu.ecx as u8), (cpu.ecx as u8)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046f9b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46f9b0); }
 let mut pc: u32 = 0x46f9b0;
 loop { match pc {
 0x46f9b0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xffffffe0u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x46f9d0; continue;
 }
 0x46f9d0 => {
  { let v = cpu.st(0); cpu.wf64(0xfffffff8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x46f9f0); f_004757b9(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = cpu.rf64(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { cpu.sub16(cpu.r16(0x8u32.wrapping_add(cpu.ebp)), 0x27fu16); }
  if cpu.zf { pc = 0x46fa01; continue; }
  pc = 0x46f9fe; continue;
 }
 0x46f9fe => {
  { cpu.fpu_control = cpu.r16(0x8u32.wrapping_add(cpu.ebp)); }
  pc = 0x46fa01; continue;
 }
 0x46fa01 => {
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046f9c7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46f9c7); }
 let mut pc: u32 = 0x46f9c7;
 loop { match pc {
 0x46f9c7 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xffffffe0u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.st(0); cpu.wf64(0xfffffff8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x46f9f0); f_004757b9(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = cpu.rf64(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { cpu.sub16(cpu.r16(0x8u32.wrapping_add(cpu.ebp)), 0x27fu16); }
  if cpu.zf { pc = 0x46fa01; continue; }
  pc = 0x46f9fe; continue;
 }
 0x46f9fe => {
  { cpu.fpu_control = cpu.r16(0x8u32.wrapping_add(cpu.ebp)); }
  pc = 0x46fa01; continue;
 }
 0x46fa01 => {
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046fa10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46fa10); }
 let mut pc: u32 = 0x46fa10;
 loop { match pc {
 0x46fa10 => {
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.round(cpu.st(0)); cpu.set_st(0, v); }
  { let v = cpu.st(0) - cpu.st(1); cpu.set_st(1, v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let v = 2f64.powf(cpu.st(0)) - 1.0; cpu.set_st(0, v); }
  { cpu.fpush(1.0); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { cpu.fscale(); }
  { let v = cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046fa25(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46fa25); }
 let mut pc: u32 = 0x46fa25;
 loop { match pc {
 0x46fa25 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx & 0x300u32; cpu.edx = v; }
  { let v: u32 = cpu.or32(cpu.edx, 0x7fu32); cpu.edx = v; }
  { let v: u16 = (cpu.edx as u16); cpu.w16(0x6u32.wrapping_add(cpu.esp), v); }
  { cpu.fpu_control = cpu.r16(0x6u32.wrapping_add(cpu.esp)); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046fa3c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46fa3c); }
 let mut pc: u32 = 0x46fa3c;
 loop { match pc {
 0x46fa3c => {
  { cpu.and32(cpu.eax, 0x80000u32); }
  if cpu.zf { pc = 0x46fa49; continue; }
  pc = 0x46fa43; continue;
 }
 0x46fa43 => {
  { let v: u32 = 0x7u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46fa49 => {
  { let v = cpu.st(0) + cpu.rf64(0x47be00u32); cpu.set_st(0, v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046fa55(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46fa55); }
 let mut pc: u32 = 0x46fa55;
 loop { match pc {
 0x46fa55 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x7ff00000u32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x7ff00000u32); }
  if cpu.zf { pc = 0x46fa67; continue; }
  pc = 0x46fa64; continue;
 }
 0x46fa64 => {
  { let v = cpu.rf64(0x0u32.wrapping_add(cpu.edx)); cpu.fpush(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46fa67 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xau32); cpu.esp = v; }
  { let v: u32 = cpu.eax | 0x7fff0000u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x6u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.shld32(cpu.eax, cpu.ecx, 11u32); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 11u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf80(0x0u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xau32); cpu.esp = v; }
  { cpu.and32(cpu.eax, 0x0u32); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046fa98(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46fa98); }
 let mut pc: u32 = 0x46fa98;
 loop { match pc {
 0x46fa98 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x7ff00000u32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x7ff00000u32); }
  if cpu.zf { pc = 0x46faa9; continue; }
  pc = 0x46faa8; continue;
 }
 0x46faa8 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46faa9 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046fb9c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46fb9c); }
 let mut pc: u32 = 0x46fb9c;
 loop { match pc {
 0x46fb9c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xeu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = cpu.eax.wrapping_add(0x3feu32); cpu.eax = v; }
  { let v: u16 = (cpu.ecx as u16) & 0x800fu16; cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v = cpu.st(0); cpu.wf64(0xfffffff8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u32 = cpu.shl32(cpu.eax, 4u32); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.ecx); cpu.eax = v; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0xfffffffeu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.rf64(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046fbc5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46fbc5); }
 let mut pc: u32 = 0x46fbc5;
 loop { match pc {
 0x46fbc5 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0x7ff00000u32); }
  if !cpu.zf { pc = 0x46fbdc; continue; }
  pc = 0x46fbd3; continue;
 }
 0x46fbd3 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), cpu.edx); }
  if !cpu.zf { pc = 0x46fbee; continue; }
  pc = 0x46fbd8; continue;
 }
 0x46fbd8 => {
  { let v = 0x1u32; cpu.push(v); }
  pc = 0x46fc18; continue;
 }
 0x46fbdc => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0xfff00000u32); }
  if !cpu.zf { pc = 0x46fbee; continue; }
  pc = 0x46fbe5; continue;
 }
 0x46fbe5 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), cpu.edx); }
  if !cpu.zf { pc = 0x46fbee; continue; }
  pc = 0x46fbea; continue;
 }
 0x46fbea => {
  { let v = 0x2u32; cpu.push(v); }
  pc = 0x46fc18; continue;
 }
 0x46fbee => {
  { let v: u32 = cpu.r32(0xeu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x7ff8u32; cpu.eax = v; }
  { let v: u32 = cpu.ecx & cpu.eax; cpu.ecx = v; }
  { cpu.sub16((cpu.ecx as u16), (cpu.eax as u16)); }
  if !cpu.zf { pc = 0x46fc01; continue; }
  pc = 0x46fbfd; continue;
 }
 0x46fbfd => {
  { let v = 0x3u32; cpu.push(v); }
  pc = 0x46fc18; continue;
 }
 0x46fc01 => {
  { cpu.sub16((cpu.ecx as u16), 0x7ff0u16); }
  if !cpu.zf { pc = 0x46fc1b; continue; }
  pc = 0x46fc08; continue;
 }
 0x46fc08 => {
  { cpu.and32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0x7ffffu32); }
  if !cpu.zf { pc = 0x46fc16; continue; }
  pc = 0x46fc11; continue;
 }
 0x46fc11 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), cpu.edx); }
  if cpu.zf { pc = 0x46fc1b; continue; }
  pc = 0x46fc16; continue;
 }
 0x46fc16 => {
  { let v = 0x4u32; cpu.push(v); }
  pc = 0x46fc18; continue;
 }
 0x46fc18 => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46fc1b => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046fc1f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46fc1f); }
 let mut pc: u32 = 0x46fc1f;
 loop { match pc {
 0x46fc1f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x479610u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if !cpu.zf { pc = 0x46fc3f; continue; }
  pc = 0x46fc33; continue;
 }
 0x46fc33 => {
  { cpu.fpush(0.0); }
  { let v: u32 = cpu.xor32(cpu.esi, cpu.esi); cpu.esi = v; }
  { let v = cpu.st(0); cpu.wf64(0xfffffff8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  pc = 0x46fcd5; continue;
 }
 0x46fc3f => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.and16(cpu.r16(0xeu32.wrapping_add(cpu.ebp)), 0x7ff0u16); }
  if !cpu.zf { pc = 0x46fcae; continue; }
  pc = 0x46fc49; continue;
 }
 0x46fc49 => {
  { cpu.and32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0xfffffu32); }
  if !cpu.zf { pc = 0x46fc57; continue; }
  pc = 0x46fc52; continue;
 }
 0x46fc52 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), cpu.ecx); }
  if cpu.zf { pc = 0x46fcae; continue; }
  pc = 0x46fc57; continue;
 }
 0x46fc57 => {
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x479610u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = 0xfffffc03u32; cpu.esi = v; }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if !cpu.cf { pc = 0x46fc6f; continue; }
  pc = 0x46fc6a; continue;
 }
 0x46fc6a => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x46fc71; continue;
 }
 0x46fc6f => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x46fc71; continue;
 }
 0x46fc71 => {
  { cpu.and8(cpu.r8(0xeu32.wrapping_add(cpu.ebp)), 0x10u8); }
  if !cpu.zf { pc = 0x46fc8a; continue; }
  pc = 0x46fc77; continue;
 }
 0x46fc77 => {
  { let v: u32 = cpu.shl32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 1u32); cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { cpu.and8(cpu.r8(0xbu32.wrapping_add(cpu.ebp)), 0x80u8); }
  if cpu.zf { pc = 0x46fc84; continue; }
  pc = 0x46fc80; continue;
 }
 0x46fc80 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)) | 0x1u32; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x46fc84; continue;
 }
 0x46fc84 => {
  { let v: u32 = cpu.shl32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 1u32); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  pc = 0x46fc71; continue;
 }
 0x46fc8a => {
  { let v: u16 = cpu.r16(0xeu32.wrapping_add(cpu.ebp)) & 0xffefu16; cpu.w16(0xeu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.zf { pc = 0x46fc98; continue; }
  pc = 0x46fc94; continue;
 }
 0x46fc94 => {
  { let v: u8 = cpu.r8(0xfu32.wrapping_add(cpu.ebp)) | 0x80u8; cpu.w8(0xfu32.wrapping_add(cpu.ebp), v); }
  pc = 0x46fc98; continue;
 }
 0x46fc98 => {
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x46fca6); f_0046fb9c(cpu);
  { let v = cpu.st(0); cpu.wf64(0xfffffff8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  pc = 0x46fcd5; continue;
 }
 0x46fcae => {
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x46fcbc); f_0046fb9c(cpu);
  { let v: u32 = cpu.r32(0xeu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0xfffffff8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u32 = cpu.shr32(cpu.eax, 4u32); cpu.eax = v; }
  { let v: u16 = (cpu.eax as u16) & 0x7ffu16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.esi = v; }
  { let v: u32 = cpu.sub32(cpu.esi, 0x3feu32); cpu.esi = v; }
  pc = 0x46fcd5; continue;
 }
 0x46fcd5 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.rf64(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046fce0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46fce0); }
 let mut pc: u32 = 0x46fce0;
 loop { match pc {
 0x46fce0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { cpu.sub32(cpu.r32(0x48316cu32), 0x0u32); }
  if !cpu.zf { pc = 0x46fd15; continue; }
  pc = 0x46fcec; continue;
 }
 0x46fcec => {
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.rf64(0xcu32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { cpu.fpush(0.0); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf64(0xcu32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x46fd10); f_00470296(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x24u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46fd15 => {
  cpu.push(0x46fd1a); f_0046a481(cpu);
  { let v = 0xffffu32; cpu.push(v); }
  { let v: u32 = 0x21u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x46fd2d); f_004703b5(cpu);
  { let v = cpu.rf64(0xcu32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046fd34(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46fd34); }
 let mut pc: u32 = 0x46fd34;
 loop { match pc {
 0x46fd34 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x58u32); cpu.esp = v; }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x46fd49); f_0047007f(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x46fd72; continue; }
  pc = 0x46fd50; continue;
 }
 0x46fd50 => {
  { let v: u32 = 0x18u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)) & 0xfffffffeu32; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x20u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffa8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46fd6f); f_0046fdcc(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x18u32); cpu.esp = v; }
  pc = 0x46fd72; continue;
 }
 0x46fd72 => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x46fd7a); f_0047036b(cpu);
  { cpu.sub32(cpu.r32(0x48316cu32), 0x0u32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x46fdb0; continue; }
  pc = 0x46fd84; continue;
 }
 0x46fd84 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46fdb0; continue; }
  pc = 0x46fd88; continue;
 }
 0x46fd88 => {
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.rf64(0x18u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { cpu.fpush(0.0); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf64(0x10u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46fdab); f_00470296(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x24u32); cpu.esp = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46fdb0 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46fdb6); f_0047031e(cpu);
  { let v: u32 = 0xffffu32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x46fdc5); f_004703b5(cpu);
  { let v = cpu.rf64(0x18u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046fdcc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46fdcc); }
 let mut pc: u32 = 0x46fdcc;
 loop { match pc {
 0x46fdcc => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = cpu.r8(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), 0x10u8); }
  if cpu.zf { pc = 0x46fdfe; continue; }
  pc = 0x46fdf1; continue;
 }
 0x46fdf1 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0xc000008fu32; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)) | cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  pc = 0x46fdfe; continue;
 }
 0x46fdfe => {
  { cpu.and8((cpu.ecx as u8), 0x2u8); }
  if cpu.zf { pc = 0x46fe11; continue; }
  pc = 0x46fe03; continue;
 }
 0x46fe03 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0xc0000093u32; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)) | 0x2u32; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  pc = 0x46fe11; continue;
 }
 0x46fe11 => {
  { cpu.and8((cpu.ebx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x46fe23; continue; }
  pc = 0x46fe15; continue;
 }
 0x46fe15 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0xc0000091u32; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)) | 0x4u32; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  pc = 0x46fe23; continue;
 }
 0x46fe23 => {
  { cpu.and8((cpu.ecx as u8), 0x4u8); }
  if cpu.zf { pc = 0x46fe36; continue; }
  pc = 0x46fe28; continue;
 }
 0x46fe28 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0xc000008eu32; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)) | 0x8u32; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  pc = 0x46fe36; continue;
 }
 0x46fe36 => {
  { cpu.and8((cpu.ecx as u8), 0x8u8); }
  if cpu.zf { pc = 0x46fe49; continue; }
  pc = 0x46fe3b; continue;
 }
 0x46fe3b => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0xc0000090u32; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)) | 0x10u32; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  pc = 0x46fe49; continue;
 }
 0x46fe49 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.edx & 0xffffffefu32; cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 4u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx | cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.ecx & 0x4u32; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 1u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx & 0xfffffff7u32; cpu.edx = v; }
  { let v: u32 = cpu.ecx | cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 1u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x4u32; cpu.ecx = v; }
  { let v: u32 = cpu.edx & 0xfffffffbu32; cpu.edx = v; }
  { let v: u32 = cpu.ecx | cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 3u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.edx & 0xfffffffdu32; cpu.edx = v; }
  { let v: u32 = cpu.ecx | cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.edx & 0xfffffffeu32; cpu.edx = v; }
  { let v: u32 = cpu.ecx | cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x46fec7); f_00470398(cpu);
  { cpu.and8((cpu.ebx as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x46fed2; continue; }
  pc = 0x46fecb; continue;
 }
 0x46fecb => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)) | 0x10u32; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x46fed2; continue;
 }
 0x46fed2 => {
  { cpu.and8((cpu.eax as u8), 0x4u8); }
  if cpu.zf { pc = 0x46fedd; continue; }
  pc = 0x46fed6; continue;
 }
 0x46fed6 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)) | 0x8u32; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x46fedd; continue;
 }
 0x46fedd => {
  { cpu.and8((cpu.eax as u8), 0x8u8); }
  if cpu.zf { pc = 0x46fee8; continue; }
  pc = 0x46fee1; continue;
 }
 0x46fee1 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)) | 0x4u32; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x46fee8; continue;
 }
 0x46fee8 => {
  { cpu.and8((cpu.eax as u8), 0x10u8); }
  if cpu.zf { pc = 0x46fef2; continue; }
  pc = 0x46feec; continue;
 }
 0x46feec => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)) | cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x46fef2; continue;
 }
 0x46fef2 => {
  { cpu.and8((cpu.eax as u8), 0x20u8); }
  if cpu.zf { pc = 0x46fefc; continue; }
  pc = 0x46fef6; continue;
 }
 0x46fef6 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)) | cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x46fefc; continue;
 }
 0x46fefc => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0xc00u32; cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.eax, cpu.ecx); cpu.eax = v; }
  if cpu.zf { pc = 0x46ff3b; continue; }
  pc = 0x46ff07; continue;
 }
 0x46ff07 => {
  { cpu.sub32(cpu.eax, 0x400u32); }
  if cpu.zf { pc = 0x46ff2d; continue; }
  pc = 0x46ff0e; continue;
 }
 0x46ff0e => {
  { cpu.sub32(cpu.eax, 0x800u32); }
  if cpu.zf { pc = 0x46ff21; continue; }
  pc = 0x46ff15; continue;
 }
 0x46ff15 => {
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.zf { pc = 0x46ff41; continue; }
  pc = 0x46ff19; continue;
 }
 0x46ff19 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)) | 0x3u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x46ff41; continue;
 }
 0x46ff21 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0xfffffffeu32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx | cpu.edi; cpu.ecx = v; }
  pc = 0x46ff37; continue;
 }
 0x46ff2d => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0xfffffffdu32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx | cpu.ebx; cpu.ecx = v; }
  pc = 0x46ff37; continue;
 }
 0x46ff37 => {
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x46ff41; continue;
 }
 0x46ff3b => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)) & 0xfffffffcu32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x46ff41; continue;
 }
 0x46ff41 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x300u32; cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.eax, cpu.ecx); cpu.eax = v; }
  if cpu.zf { pc = 0x46ff6c; continue; }
  pc = 0x46ff4c; continue;
 }
 0x46ff4c => {
  { cpu.sub32(cpu.eax, 0x200u32); }
  if cpu.zf { pc = 0x46ff5f; continue; }
  pc = 0x46ff53; continue;
 }
 0x46ff53 => {
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.zf { pc = 0x46ff79; continue; }
  pc = 0x46ff57; continue;
 }
 0x46ff57 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)) & 0xffffffe3u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x46ff79; continue;
 }
 0x46ff5f => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0xffffffe7u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx | 0x4u32; cpu.ecx = v; }
  pc = 0x46ff77; continue;
 }
 0x46ff6c => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0xffffffebu32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx | 0x8u32; cpu.ecx = v; }
  pc = 0x46ff77; continue;
 }
 0x46ff77 => {
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x46ff79; continue;
 }
 0x46ff79 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0xfffu32; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx & 0xfffe001fu32; cpu.edx = v; }
  { let v: u32 = cpu.ecx | cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)) | cpu.ebx; cpu.w32(0x20u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0xffffffe3u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx | cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.rf64(0x0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf64(0x10u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.eax)) | cpu.ebx; cpu.w32(0x50u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0xffffffe3u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx | cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x50u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.rf64(0x0u32.wrapping_add(cpu.edi)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf64(0x40u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  cpu.push(0x46ffd7); f_004703a6(cpu);
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x479190u32); cpu.push(0x46ffe7); cpu.call(t);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.eax)), 0x10u8); }
  if cpu.zf { pc = 0x46fff3; continue; }
  pc = 0x46fff0; continue;
 }
 0x46fff0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) & 0xfffffffeu32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x46fff3; continue;
 }
 0x46fff3 => {
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.eax)), 0x8u8); }
  if cpu.zf { pc = 0x46fffc; continue; }
  pc = 0x46fff9; continue;
 }
 0x46fff9 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) & 0xfffffffbu32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x46fffc; continue;
 }
 0x46fffc => {
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.eax)), 0x4u8); }
  if cpu.zf { pc = 0x470005; continue; }
  pc = 0x470002; continue;
 }
 0x470002 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) & 0xfffffff7u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x470005; continue;
 }
 0x470005 => {
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.eax)), 0x2u8); }
  if cpu.zf { pc = 0x47000e; continue; }
  pc = 0x47000b; continue;
 }
 0x47000b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) & 0xffffffefu32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x47000e; continue;
 }
 0x47000e => {
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.eax)), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x470016; continue; }
  pc = 0x470013; continue;
 }
 0x470013 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) & 0xffffffdfu32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x470016; continue;
 }
 0x470016 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = 0xfffff3ffu32; cpu.edx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { let v: u32 = cpu.sub32(cpu.ecx, 0x0u32); cpu.ecx = v; }
  if cpu.zf { pc = 0x47004a; continue; }
  pc = 0x470025; continue;
 }
 0x470025 => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if cpu.zf { pc = 0x47003e; continue; }
  pc = 0x470028; continue;
 }
 0x470028 => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if cpu.zf { pc = 0x470034; continue; }
  pc = 0x47002b; continue;
 }
 0x47002b => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { pc = 0x47004c; continue; }
  pc = 0x47002e; continue;
 }
 0x47002e => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)) | 0xcu8; cpu.w8(0x1u32.wrapping_add(cpu.esi), v); }
  pc = 0x47004c; continue;
 }
 0x470034 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u8 = ((cpu.ecx >> 8) as u8) & 0xfbu8; cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u8 = ((cpu.ecx >> 8) as u8) | 0x8u8; cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  pc = 0x470046; continue;
 }
 0x47003e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u8 = ((cpu.ecx >> 8) as u8) & 0xf7u8; cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u8 = ((cpu.ecx >> 8) as u8) | 0x4u8; cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  pc = 0x470046; continue;
 }
 0x470046 => {
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x47004c; continue;
 }
 0x47004a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) & cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x47004c; continue;
 }
 0x47004c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x7u32; cpu.ecx = v; }
  { let v: u32 = cpu.sub32(cpu.ecx, 0x0u32); cpu.ecx = v; }
  if cpu.zf { pc = 0x47006c; continue; }
  pc = 0x470059; continue;
 }
 0x470059 => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if cpu.zf { pc = 0x470063; continue; }
  pc = 0x47005c; continue;
 }
 0x47005c => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { pc = 0x470075; continue; }
  pc = 0x47005f; continue;
 }
 0x47005f => {
  { let v: u32 = cpu.and32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x470075; continue;
 }
 0x470063 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & cpu.edx; cpu.ecx = v; }
  { let v: u8 = cpu.or8(((cpu.ecx >> 8) as u8), 0x2u8); cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  pc = 0x470073; continue;
 }
 0x47006c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & cpu.edx; cpu.ecx = v; }
  { let v: u8 = cpu.or8(((cpu.ecx >> 8) as u8), 0x3u8); cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  pc = 0x470073; continue;
 }
 0x470073 => {
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x470075; continue;
 }
 0x470075 => {
  { let v = cpu.rf64(0x40u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0047007f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x47007f); }
 let mut pc: u32 = 0x47007f;
 loop { match pc {
 0x47007f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.edi & 0x1fu32; cpu.edi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { cpu.and8((cpu.eax as u8), 0x8u8); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  if cpu.zf { pc = 0x4700aa; continue; }
  pc = 0x470096; continue;
 }
 0x470096 => {
  { cpu.and8(cpu.r8(0x10u32.wrapping_add(cpu.ebp)), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x4700aa; continue; }
  pc = 0x47009b; continue;
 }
 0x47009b => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4700a1); f_004703d8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.edi & 0xfffffff7u32; cpu.edi = v; }
  pc = 0x470274; continue;
 }
 0x4700aa => {
  { cpu.and8((cpu.eax as u8), 0x4u8); }
  if cpu.zf { pc = 0x4700c4; continue; }
  pc = 0x4700ae; continue;
 }
 0x4700ae => {
  { cpu.and8(cpu.r8(0x10u32.wrapping_add(cpu.ebp)), 0x4u8); }
  if cpu.zf { pc = 0x4700c4; continue; }
  pc = 0x4700b4; continue;
 }
 0x4700b4 => {
  { let v = 0x4u32; cpu.push(v); }
  cpu.push(0x4700bb); f_004703d8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.edi & 0xfffffffbu32; cpu.edi = v; }
  pc = 0x470274; continue;
 }
 0x4700c4 => {
  { cpu.and8((cpu.ebx as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x47019e; continue; }
  pc = 0x4700cc; continue;
 }
 0x4700cc => {
  { cpu.and8(cpu.r8(0x10u32.wrapping_add(cpu.ebp)), 0x8u8); }
  if cpu.zf { pc = 0x47019e; continue; }
  pc = 0x4700d6; continue;
 }
 0x4700d6 => {
  { let v = 0x8u32; cpu.push(v); }
  cpu.push(0x4700dd); f_004703d8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = 0xc00u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, cpu.eax); cpu.ecx = v; }
  if cpu.zf { pc = 0x470176; continue; }
  pc = 0x4700ee; continue;
 }
 0x4700ee => {
  { cpu.sub32(cpu.ecx, 0x400u32); }
  if cpu.zf { pc = 0x47014e; continue; }
  pc = 0x4700f6; continue;
 }
 0x4700f6 => {
  { cpu.sub32(cpu.ecx, 0x800u32); }
  if cpu.zf { pc = 0x470126; continue; }
  pc = 0x4700fe; continue;
 }
 0x4700fe => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if !cpu.zf { pc = 0x470196; continue; }
  pc = 0x470106; continue;
 }
 0x470106 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.rf64(0x0u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x479610u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.rf64(0x482b20u32); cpu.fpush(v); }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if (!cpu.cf && !cpu.zf) { pc = 0x47011e; continue; }
  pc = 0x47011c; continue;
 }
 0x47011c => {
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  pc = 0x47011e; continue;
 }
 0x47011e => {
  { let v = cpu.st(0); cpu.wf64(0xfffffff4u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf64(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  pc = 0x470194; continue;
 }
 0x470126 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.rf64(0x0u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x479610u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if (cpu.cf || cpu.zf) { pc = 0x47013e; continue; }
  pc = 0x470136; continue;
 }
 0x470136 => {
  { let v = cpu.rf64(0x482b10u32); cpu.fpush(v); }
  pc = 0x470146; continue;
 }
 0x47013e => {
  { let v = cpu.rf64(0x482b20u32); cpu.fpush(v); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  pc = 0x470146; continue;
 }
 0x470146 => {
  { let v = cpu.st(0); cpu.wf64(0xfffffff4u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf64(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  pc = 0x470194; continue;
 }
 0x47014e => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.rf64(0x0u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x479610u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if (cpu.cf || cpu.zf) { pc = 0x470166; continue; }
  pc = 0x47015e; continue;
 }
 0x47015e => {
  { let v = cpu.rf64(0x482b20u32); cpu.fpush(v); }
  pc = 0x47016e; continue;
 }
 0x470166 => {
  { let v = cpu.rf64(0x482b10u32); cpu.fpush(v); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  pc = 0x47016e; continue;
 }
 0x47016e => {
  { let v = cpu.st(0); cpu.wf64(0xfffffff4u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf64(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  pc = 0x470194; continue;
 }
 0x470176 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.rf64(0x0u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x479610u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.rf64(0x482b10u32); cpu.fpush(v); }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if (!cpu.cf && !cpu.zf) { pc = 0x47018e; continue; }
  pc = 0x47018c; continue;
 }
 0x47018c => {
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  pc = 0x47018e; continue;
 }
 0x47018e => {
  { let v = cpu.st(0); cpu.wf64(0xfffffff4u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf64(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  pc = 0x470194; continue;
 }
 0x470194 => {
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.ecx), v); cpu.fpop(); }
  pc = 0x470196; continue;
 }
 0x470196 => {
  { let v: u32 = cpu.edi & 0xfffffffeu32; cpu.edi = v; }
  pc = 0x470274; continue;
 }
 0x47019e => {
  { cpu.and8((cpu.eax as u8), 0x2u8); }
  if cpu.zf { pc = 0x470274; continue; }
  pc = 0x4701a6; continue;
 }
 0x4701a6 => {
  { cpu.and8(cpu.r8(0x10u32.wrapping_add(cpu.ebp)), 0x10u8); }
  if cpu.zf { pc = 0x470274; continue; }
  pc = 0x4701b0; continue;
 }
 0x4701b0 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { cpu.and8((cpu.eax as u8), 0x10u8); }
  if cpu.zf { pc = 0x4701b9; continue; }
  pc = 0x4701b7; continue;
 }
 0x4701b7 => {
  { let v: u32 = cpu.ebx; cpu.esi = v; }
  pc = 0x4701b9; continue;
 }
 0x4701b9 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.rf64(0x0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf64(0xfffffff4u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf64(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x479610u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if cpu.zf { pc = 0x470262; continue; }
  pc = 0x4701d3; continue;
 }
 0x4701d3 => {
  { let v = cpu.rf64(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x4701e4); f_0046fc1f(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0xfffffff4u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u32 = 0xfffffa00u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0xfffffbceu32); }
  if (cpu.sf == cpu.of) { pc = 0x470204; continue; }
  pc = 0x4701fb; continue;
 }
 0x4701fb => {
  { cpu.fpush(0.0); }
  { let v: u32 = cpu.ebx; cpu.esi = v; }
  { let v = cpu.st(0); cpu.wf64(0xfffffff4u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  pc = 0x470258; continue;
 }
 0x470204 => {
  { let v = cpu.rf64(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x479610u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if !cpu.cf { pc = 0x470216; continue; }
  pc = 0x470212; continue;
 }
 0x470212 => {
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  pc = 0x470218; continue;
 }
 0x470216 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  pc = 0x470218; continue;
 }
 0x470218 => {
  { let v: u8 = cpu.r8(0xfffffffau32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0xfu32; cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) | 0x10u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0xfffffffau32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xfffffc03u32; cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x47024c; continue; }
  pc = 0x47022d; continue;
 }
 0x47022d => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ecx); cpu.eax = v; }
  pc = 0x47022f; continue;
 }
 0x47022f => {
  { cpu.and8(cpu.r8(0xfffffff4u32.wrapping_add(cpu.ebp)), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x47023a; continue; }
  pc = 0x470234; continue;
 }
 0x470234 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x47023a; continue; }
  pc = 0x470238; continue;
 }
 0x470238 => {
  { let v: u32 = cpu.ebx; cpu.esi = v; }
  pc = 0x47023a; continue;
 }
 0x47023a => {
  { let v: u32 = cpu.shr32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)), 1u32); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { cpu.and8(cpu.r8(0xfffffff8u32.wrapping_add(cpu.ebp)), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x470246; continue; }
  pc = 0x470242; continue;
 }
 0x470242 => {
  { let v: u8 = cpu.r8(0xfffffff7u32.wrapping_add(cpu.ebp)) | 0x80u8; cpu.w8(0xfffffff7u32.wrapping_add(cpu.ebp), v); }
  pc = 0x470246; continue;
 }
 0x470246 => {
  { let v: u32 = cpu.shr32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)), 1u32); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x47022f; continue; }
  pc = 0x47024c; continue;
 }
 0x47024c => {
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x470258; continue; }
  pc = 0x470250; continue;
 }
 0x470250 => {
  { let v = cpu.rf64(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf64(0xfffffff4u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  pc = 0x470258; continue;
 }
 0x470258 => {
  { let v = cpu.rf64(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  pc = 0x470264; continue;
 }
 0x470262 => {
  { let v: u32 = cpu.ebx; cpu.esi = v; }
  pc = 0x470264; continue;
 }
 0x470264 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  if cpu.zf { pc = 0x470271; continue; }
  pc = 0x470269; continue;
 }
 0x470269 => {
  { let v = 0x10u32; cpu.push(v); }
  cpu.push(0x470270); f_004703d8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x470271; continue;
 }
 0x470271 => {
  { let v: u32 = cpu.edi & 0xfffffffdu32; cpu.edi = v; }
  pc = 0x470274; continue;
 }
 0x470274 => {
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.ebp)), 0x10u8); }
  if cpu.zf { pc = 0x47028b; continue; }
  pc = 0x47027a; continue;
 }
 0x47027a => {
  { cpu.and8(cpu.r8(0x10u32.wrapping_add(cpu.ebp)), 0x20u8); }
  if cpu.zf { pc = 0x47028b; continue; }
  pc = 0x470280; continue;
 }
 0x470280 => {
  { let v = 0x20u32; cpu.push(v); }
  cpu.push(0x470287); f_004703d8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.edi & 0xffffffefu32; cpu.edi = v; }
  pc = 0x47028b; continue;
 }
 0x47028b => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u8 = (cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00470296(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x470296); }
 let mut pc: u32 = 0x470296;
 loop { match pc {
 0x470296 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x20u32); cpu.esp = v; }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4702a4); f_00470346(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x470301; continue; }
  pc = 0x4702ac; continue;
 }
 0x4702ac => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = 0xffffu32; cpu.push(v); }
  { let v = cpu.r32(0x28u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x4702e4); f_004703b5(cpu);
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4702ed); f_00475889(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4702fb; continue; }
  pc = 0x4702f4; continue;
 }
 0x4702f4 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4702fa); f_0047031e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4702fb; continue;
 }
 0x4702fb => {
  { let v = cpu.rf64(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x470301 => {
  { let v = 0xffffu32; cpu.push(v); }
  { let v = cpu.r32(0x28u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x47030e); f_004703b5(cpu);
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x470316); f_0047031e(cpu);
  { let v = cpu.rf64(0x20u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0047031e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x47031e); }
 let mut pc: u32 = 0x47031e;
 loop { match pc {
 0x47031e => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if cpu.zf { pc = 0x47033a; continue; }
  pc = 0x470327; continue;
 }
 0x470327 => {
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x470345; continue; }
  pc = 0x470329; continue;
 }
 0x470329 => {
  { cpu.sub32(cpu.eax, 0x3u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x470345; continue; }
  pc = 0x47032e; continue;
 }
 0x47032e => {
  cpu.push(0x470333); f_0046a481(cpu);
  { let v: u32 = 0x22u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x47033a => {
  cpu.push(0x47033f); f_0046a481(cpu);
  { let v: u32 = 0x21u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x470345; continue;
 }
 0x470345 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00470346(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x470346); }
 let mut pc: u32 = 0x470346;
 loop { match pc {
 0x470346 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = 0x482b38u32; cpu.eax = v; }
  pc = 0x47034d; continue;
 }
 0x47034d => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.r32(0x4u32.wrapping_add(cpu.esp))); }
  if cpu.zf { pc = 0x470363; continue; }
  pc = 0x470355; continue;
 }
 0x470355 => {
  { let v: u32 = cpu.eax.wrapping_add(0x8u32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, 0x482c10u32); }
  if (cpu.sf != cpu.of) { pc = 0x47034d; continue; }
  pc = 0x470360; continue;
 }
 0x470360 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x470363 => {
  { let v: u32 = cpu.r32(0x482b3cu32.wrapping_add(cpu.ecx.wrapping_mul(8))); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0047036b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x47036b); }
 let mut pc: u32 = 0x47036b;
 loop { match pc {
 0x47036b => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.esp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), 0x20u8); }
  if cpu.zf { pc = 0x470377; continue; }
  pc = 0x470373; continue;
 }
 0x470373 => {
  { let v = 0x5u32; cpu.push(v); }
  pc = 0x47038d; continue;
 }
 0x470377 => {
  { cpu.and8((cpu.eax as u8), 0x8u8); }
  if cpu.zf { pc = 0x47037f; continue; }
  pc = 0x47037b; continue;
 }
 0x47037b => {
  { let v = 0x1u32; cpu.push(v); }
  pc = 0x47038d; continue;
 }
 0x47037f => {
  { cpu.and8((cpu.eax as u8), 0x4u8); }
  if cpu.zf { pc = 0x470387; continue; }
  pc = 0x470383; continue;
 }
 0x470383 => {
  { let v = 0x2u32; cpu.push(v); }
  pc = 0x47038d; continue;
 }
 0x470387 => {
  { cpu.and8((cpu.eax as u8), 0x1u8); }
  if cpu.zf { pc = 0x47038f; continue; }
  pc = 0x47038b; continue;
 }
 0x47038b => {
  { let v = 0x3u32; cpu.push(v); }
  pc = 0x47038d; continue;
 }
 0x47038d => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x47038f => {
  { let v: u32 = (cpu.eax as u8) as u32; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x2u32; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 1u32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00470398(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x470398); }
 let mut pc: u32 = 0x470398;
 loop { match pc {
 0x470398 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  {  }
  { let v = cpu.fstatus(); cpu.w16(0xfffffffeu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r16(0xfffffffeu32.wrapping_add(cpu.ebp)) as i16 as i32 as u32; cpu.eax = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004703a6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4703a6); }
 let mut pc: u32 = 0x4703a6;
 loop { match pc {
 0x4703a6 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.fstatus(); cpu.w16(0xfffffffeu32.wrapping_add(cpu.ebp), v); }
  {  }
  { let v: u32 = cpu.r16(0xfffffffeu32.wrapping_add(cpu.ebp)) as i16 as i32 as u32; cpu.eax = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004703b5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4703b5); }
 let mut pc: u32 = 0x4703b5;
 loop { match pc {
 0x4703b5 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  {  }
  { let v = cpu.fpu_control; cpu.w16(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax & cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.or32(cpu.ecx, cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { cpu.fpu_control = cpu.r16(0xcu32.wrapping_add(cpu.ebp)); }
  { let v: u32 = cpu.r16(0xfffffffcu32.wrapping_add(cpu.ebp)) as i16 as i32 as u32; cpu.eax = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004703d8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4703d8); }
 let mut pc: u32 = 0x4703d8;
 loop { match pc {
 0x4703d8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u8 = cpu.r8(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), 0x1u8); }
  if cpu.zf { pc = 0x4703ef; continue; }
  pc = 0x4703e5; continue;
 }
 0x4703e5 => {
  { let v = cpu.rf80(0x482c10u32); cpu.fpush(v); }
  { let v = cpu.fi32(cpu.st(0)); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  {  }
  pc = 0x4703ef; continue;
 }
 0x4703ef => {
  { cpu.and8((cpu.ecx as u8), 0x8u8); }
  if cpu.zf { pc = 0x470404; continue; }
  pc = 0x4703f4; continue;
 }
 0x4703f4 => {
  {  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = cpu.rf80(0x482c10u32); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf64(0xfffffff8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  {  }
  {  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  pc = 0x470404; continue;
 }
 0x470404 => {
  { cpu.and8((cpu.ecx as u8), 0x10u8); }
  if cpu.zf { pc = 0x470413; continue; }
  pc = 0x470409; continue;
 }
 0x470409 => {
  { let v = cpu.rf80(0x482c1cu32); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf64(0xfffffff8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  {  }
  pc = 0x470413; continue;
 }
 0x470413 => {
  { cpu.and8((cpu.ecx as u8), 0x4u8); }
  if cpu.zf { pc = 0x470421; continue; }
  pc = 0x470418; continue;
 }
 0x470418 => {
  { cpu.fpush(0.0); }
  { cpu.fpush(1.0); }
  { let v = cpu.st(0) / cpu.st(1); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  {  }
  pc = 0x470421; continue;
 }
 0x470421 => {
  { cpu.and8((cpu.ecx as u8), 0x20u8); }
  if cpu.zf { pc = 0x47042c; continue; }
  pc = 0x470426; continue;
 }
 0x470426 => {
  { cpu.fpush(std::f64::consts::PI); }
  { let v = cpu.st(0); cpu.wf64(0xfffffff8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  {  }
  pc = 0x47042c; continue;
 }
 0x47042c => {
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0047042e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x47042e); }
 let mut pc: u32 = 0x47042e;
 loop { match pc {
 0x47042e => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { cpu.and8((cpu.eax as u8), 0x82u8); }
  if cpu.zf { pc = 0x47053a; continue; }
  pc = 0x470444; continue;
 }
 0x470444 => {
  { cpu.and8((cpu.eax as u8), 0x40u8); }
  if !cpu.zf { pc = 0x47053a; continue; }
  pc = 0x47044c; continue;
 }
 0x47044c => {
  { cpu.and8((cpu.eax as u8), 0x1u8); }
  if cpu.zf { pc = 0x470466; continue; }
  pc = 0x470450; continue;
 }
 0x470450 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)) & 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { cpu.and8((cpu.eax as u8), 0x10u8); }
  if cpu.zf { pc = 0x47053a; continue; }
  pc = 0x47045c; continue;
 }
 0x47045c => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8) & 0xfeu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x470466; continue;
 }
 0x470466 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)) & 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.eax as u8) & 0xefu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8) | 0x2u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and16((cpu.eax as u16), 0x10cu16); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  if !cpu.zf { pc = 0x4704a0; continue; }
  pc = 0x47047e; continue;
 }
 0x47047e => {
  { cpu.sub32(cpu.esi, 0x482428u32); }
  if cpu.zf { pc = 0x47048e; continue; }
  pc = 0x470486; continue;
 }
 0x470486 => {
  { cpu.sub32(cpu.esi, 0x482448u32); }
  if !cpu.zf { pc = 0x470499; continue; }
  pc = 0x47048e; continue;
 }
 0x47048e => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x470494); f_0047588c(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x4704a0; continue; }
  pc = 0x470499; continue;
 }
 0x470499 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x47049f); f_00475775(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4704a0; continue;
 }
 0x4704a0 => {
  { cpu.and16(cpu.r16(0xcu32.wrapping_add(cpu.esi)), 0x108u16); }
  { let v = cpu.edi; cpu.push(v); }
  if cpu.zf { pc = 0x470510; continue; }
  pc = 0x4704a9; continue;
 }
 0x4704a9 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4704d0; continue; }
  pc = 0x4704c0; continue;
 }
 0x4704c0 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4704c8); f_0046cfca(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x470506; continue;
 }
 0x4704d0 => {
  { cpu.sub32(cpu.ebx, 0xffffffffu32); }
  if cpu.zf { pc = 0x4704ee; continue; }
  pc = 0x4704d5; continue;
 }
 0x4704d5 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x48ae20u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  pc = 0x4704f3; continue;
 }
 0x4704ee => {
  { let v: u32 = 0x4826a0u32; cpu.eax = v; }
  pc = 0x4704f3; continue;
 }
 0x4704f3 => {
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.eax)), 0x20u8); }
  if cpu.zf { pc = 0x470506; continue; }
  pc = 0x4704f9; continue;
 }
 0x4704f9 => {
  { let v = 0x2u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x470503); f_0046d3f8(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x470506; continue;
 }
 0x470506 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x470524; continue;
 }
 0x470510 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x47051e); f_0046cfca(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x470524; continue;
 }
 0x470524 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), cpu.edi); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  if cpu.zf { pc = 0x470530; continue; }
  pc = 0x47052a; continue;
 }
 0x47052a => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)) | 0x20u32; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x47053f; continue;
 }
 0x470530 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, 0xffu32); cpu.eax = v; }
  pc = 0x470542; continue;
 }
 0x47053a => {
  { let v: u8 = (cpu.eax as u8) | 0x20u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x47053f; continue;
 }
 0x47053f => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x470542; continue;
 }
 0x470542 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00470546(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x470546); }
 let mut pc: u32 = 0x470546;
 loop { match pc {
 0x470546 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x248u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.and8((cpu.ebx as u8), (cpu.ebx as u8)); }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x470c5f; continue; }
  pc = 0x47056b; continue;
 }
 0x47056b => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  pc = 0x47057a; continue;
 }
 0x470572 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xffffffd0u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  pc = 0x47057a; continue;
 }
 0x47057a => {
  { cpu.sub32(cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)), cpu.edx); }
  if (cpu.sf != cpu.of) { pc = 0x470c5f; continue; }
  pc = 0x470583; continue;
 }
 0x470583 => {
  { cpu.sub8((cpu.ebx as u8), 0x20u8); }
  if (cpu.sf != cpu.of) { pc = 0x47059b; continue; }
  pc = 0x470588; continue;
 }
 0x470588 => {
  { cpu.sub8((cpu.ebx as u8), 0x78u8); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x47059b; continue; }
  pc = 0x47058d; continue;
 }
 0x47058d => {
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x47bed8u32.wrapping_add(cpu.eax)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0xfu32; cpu.eax = v; }
  pc = 0x47059d; continue;
 }
 0x47059b => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x47059d; continue;
 }
 0x47059d => {
  { let v: u32 = cpu.r8(0x47bef8u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(8))) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 4u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x7u32); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffd0u32.wrapping_add(cpu.ebp), v); }
  if (!cpu.cf && !cpu.zf) { pc = 0x470c4e; continue; }
  pc = 0x4705b4; continue;
 }
 0x4705b4 => {
  pc = cpu.r32(0x470c67u32.wrapping_add(cpu.eax.wrapping_mul(4))); continue;
 }
 0x4705bb => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffccu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x470c4e; continue;
 }
 0x4705d6 => {
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, 0x20u32); cpu.eax = v; }
  if cpu.zf { pc = 0x470619; continue; }
  pc = 0x4705de; continue;
 }
 0x4705de => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x3u32); cpu.eax = v; }
  if cpu.zf { pc = 0x470610; continue; }
  pc = 0x4705e3; continue;
 }
 0x4705e3 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x8u32); cpu.eax = v; }
  if cpu.zf { pc = 0x470607; continue; }
  pc = 0x4705e8; continue;
 }
 0x4705e8 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x4705fe; continue; }
  pc = 0x4705ec; continue;
 }
 0x4705ec => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x3u32); cpu.eax = v; }
  if !cpu.zf { pc = 0x470c4e; continue; }
  pc = 0x4705f5; continue;
 }
 0x4705f5 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0x8u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x470c4e; continue;
 }
 0x4705fe => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0x4u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x470c4e; continue;
 }
 0x470607 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x470c4e; continue;
 }
 0x470610 => {
  { let v: u8 = cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0x80u8; cpu.w8(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x470c4e; continue;
 }
 0x470619 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0x2u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x470c4e; continue;
 }
 0x470622 => {
  { cpu.sub8((cpu.ebx as u8), 0x2au8); }
  if !cpu.zf { pc = 0x47064a; continue; }
  pc = 0x470627; continue;
 }
 0x470627 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x470630); f_00470d25(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  if (cpu.sf == cpu.of) { pc = 0x470c4e; continue; }
  pc = 0x47063c; continue;
 }
 0x47063c => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0x4u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  pc = 0x470642; continue;
 }
 0x470642 => {
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x470c4e; continue;
 }
 0x47064a => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0xffffffd0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  pc = 0x470642; continue;
 }
 0x470659 => {
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x470c4e; continue;
 }
 0x470661 => {
  { cpu.sub8((cpu.ebx as u8), 0x2au8); }
  if !cpu.zf { pc = 0x470684; continue; }
  pc = 0x470666; continue;
 }
 0x470666 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x47066f); f_00470d25(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  if (cpu.sf == cpu.of) { pc = 0x470c4e; continue; }
  pc = 0x47067b; continue;
 }
 0x47067b => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x470c4e; continue;
 }
 0x470684 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = 0xffffffd0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x470c4e; continue;
 }
 0x470696 => {
  { cpu.sub8((cpu.ebx as u8), 0x49u8); }
  if cpu.zf { pc = 0x4706c9; continue; }
  pc = 0x47069b; continue;
 }
 0x47069b => {
  { cpu.sub8((cpu.ebx as u8), 0x68u8); }
  if cpu.zf { pc = 0x4706c0; continue; }
  pc = 0x4706a0; continue;
 }
 0x4706a0 => {
  { cpu.sub8((cpu.ebx as u8), 0x6cu8); }
  if cpu.zf { pc = 0x4706b7; continue; }
  pc = 0x4706a5; continue;
 }
 0x4706a5 => {
  { cpu.sub8((cpu.ebx as u8), 0x77u8); }
  if !cpu.zf { pc = 0x470c4e; continue; }
  pc = 0x4706ae; continue;
 }
 0x4706ae => {
  { let v: u8 = cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)) | 0x8u8; cpu.w8(0xfffffffdu32.wrapping_add(cpu.ebp), v); }
  pc = 0x470c4e; continue;
 }
 0x4706b7 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0x10u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x470c4e; continue;
 }
 0x4706c0 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0x20u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x470c4e; continue;
 }
 0x4706c9 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edi)), 0x36u8); }
  if !cpu.zf { pc = 0x4706e2; continue; }
  pc = 0x4706ce; continue;
 }
 0x4706ce => {
  { cpu.sub8(cpu.r8(0x1u32.wrapping_add(cpu.edi)), 0x34u8); }
  if !cpu.zf { pc = 0x4706e2; continue; }
  pc = 0x4706d4; continue;
 }
 0x4706d4 => {
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u8 = cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)) | 0x80u8; cpu.w8(0xfffffffdu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x470c4e; continue;
 }
 0x4706e2 => {
  { let v: u32 = cpu.edx; cpu.w32(0xffffffd0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4706e5; continue;
 }
 0x4706e5 => {
  { let v: u32 = cpu.r32(0x4828c0u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { cpu.and8(cpu.r8(0x1u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))), 0x80u8); }
  if cpu.zf { pc = 0x470711; continue; }
  pc = 0x4706f8; continue;
 }
 0x4706f8 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x470708); f_00470c87(cpu);
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x470711; continue;
 }
 0x470711 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x470721); f_00470c87(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x470c4e; continue;
 }
 0x470729 => {
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x67u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x470951; continue; }
  pc = 0x470735; continue;
 }
 0x470735 => {
  { cpu.sub32(cpu.eax, 0x65u32); }
  if (cpu.sf == cpu.of) { pc = 0x4707d4; continue; }
  pc = 0x47073e; continue;
 }
 0x47073e => {
  { cpu.sub32(cpu.eax, 0x58u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x470832; continue; }
  pc = 0x470747; continue;
 }
 0x470747 => {
  if cpu.zf { pc = 0x4709c5; continue; }
  pc = 0x47074d; continue;
 }
 0x47074d => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x43u32); cpu.eax = v; }
  if cpu.zf { pc = 0x4707f5; continue; }
  pc = 0x470756; continue;
 }
 0x470756 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x4707ca; continue; }
  pc = 0x47075a; continue;
 }
 0x47075a => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x4707ca; continue; }
  pc = 0x47075e; continue;
 }
 0x47075e => {
  { let v: u32 = cpu.sub32(cpu.eax, 0xcu32); cpu.eax = v; }
  if !cpu.zf { pc = 0x470b50; continue; }
  pc = 0x470767; continue;
 }
 0x470767 => {
  { cpu.and16(cpu.r16(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x830u16); }
  if !cpu.zf { pc = 0x470773; continue; }
  pc = 0x47076f; continue;
 }
 0x47076f => {
  { let v: u8 = cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)) | 0x8u8; cpu.w8(0xfffffffdu32.wrapping_add(cpu.ebp), v); }
  pc = 0x470773; continue;
 }
 0x470773 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0xffffffffu32); }
  if !cpu.zf { pc = 0x470780; continue; }
  pc = 0x47077b; continue;
 }
 0x47077b => {
  { let v: u32 = 0x7fffffffu32; cpu.esi = v; }
  pc = 0x470780; continue;
 }
 0x470780 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x470789); f_00470d25(cpu);
  { cpu.and16(cpu.r16(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x810u16); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x470999; continue; }
  pc = 0x47079b; continue;
 }
 0x47079b => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x4707a8; continue; }
  pc = 0x47079f; continue;
 }
 0x47079f => {
  { let v: u32 = cpu.r32(0x482c2cu32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4707a8; continue;
 }
 0x4707a8 => {
  { let v: u32 = 0x1u32; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  pc = 0x4707b1; continue;
 }
 0x4707b1 => {
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x470990; continue; }
  pc = 0x4707bc; continue;
 }
 0x4707bc => {
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.eax)), 0x0u16); }
  if cpu.zf { pc = 0x470990; continue; }
  pc = 0x4707c6; continue;
 }
 0x4707c6 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x4707b1; continue;
 }
 0x4707ca => {
  { let v: u32 = 0x1u32; cpu.w32(0xffffffccu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ebx as u8).wrapping_add(0x20u8); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  pc = 0x4707d4; continue;
 }
 0x4707d4 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0x40u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xfffffdb8u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, cpu.edx); }
  { let v: u32 = cpu.edi; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  if (cpu.sf == cpu.of) { pc = 0x4708b8; continue; }
  pc = 0x4707e9; continue;
 }
 0x4707e9 => {
  { let v: u32 = 0x6u32; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4708c6; continue;
 }
 0x4707f5 => {
  { cpu.and16(cpu.r16(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x830u16); }
  if !cpu.zf { pc = 0x470801; continue; }
  pc = 0x4707fd; continue;
 }
 0x4707fd => {
  { let v: u8 = cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)) | 0x8u8; cpu.w8(0xfffffffdu32.wrapping_add(cpu.ebp), v); }
  pc = 0x470801; continue;
 }
 0x470801 => {
  { cpu.and16(cpu.r16(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x810u16); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  if cpu.zf { pc = 0x470848; continue; }
  pc = 0x47080d; continue;
 }
 0x47080d => {
  cpu.push(0x470812); f_00470d42(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffdb8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x47081f); f_004758b5(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x47085b; continue; }
  pc = 0x470829; continue;
 }
 0x470829 => {
  { let v: u32 = 0x1u32; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x47085b; continue;
 }
 0x470832 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x5au32); cpu.eax = v; }
  if cpu.zf { pc = 0x470869; continue; }
  pc = 0x470837; continue;
 }
 0x470837 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x9u32); cpu.eax = v; }
  if cpu.zf { pc = 0x470801; continue; }
  pc = 0x47083c; continue;
 }
 0x47083c => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x470a2b; continue; }
  pc = 0x470843; continue;
 }
 0x470843 => {
  pc = 0x470b50; continue;
 }
 0x470848 => {
  cpu.push(0x47084d); f_00470d25(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xfffffdb8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x1u32; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x47085b; continue;
 }
 0x47085b => {
  { let v: u32 = 0xfffffdb8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x470b50; continue;
 }
 0x470869 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x470872); f_00470d25(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x4708aa; continue; }
  pc = 0x470877; continue;
 }
 0x470877 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x4708aa; continue; }
  pc = 0x47087e; continue;
 }
 0x47087e => {
  { cpu.and8(cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)), 0x8u8); }
  if cpu.zf { pc = 0x47089b; continue; }
  pc = 0x470884; continue;
 }
 0x470884 => {
  { let v: u32 = cpu.r16(0x0u32.wrapping_add(cpu.eax)) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.shr32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x1u32; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x470b50; continue;
 }
 0x47089b => {
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r16(0x0u32.wrapping_add(cpu.eax)) as i16 as i32 as u32; cpu.eax = v; }
  pc = 0x470b4d; continue;
 }
 0x4708aa => {
  { let v: u32 = cpu.r32(0x482c28u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x470946; continue;
 }
 0x4708b8 => {
  if !cpu.zf { pc = 0x4708c6; continue; }
  pc = 0x4708ba; continue;
 }
 0x4708ba => {
  { cpu.sub8((cpu.ebx as u8), 0x67u8); }
  if !cpu.zf { pc = 0x4708c6; continue; }
  pc = 0x4708bf; continue;
 }
 0x4708bf => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4708c6; continue;
 }
 0x4708c6 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_add(0x8u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffb8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffbcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffdb8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffb8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4826d0u32); cpu.push(0x4708f6); cpu.call(t);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.and32(cpu.esi, 0x80u32); cpu.esi = v; }
  if cpu.zf { pc = 0x470918; continue; }
  pc = 0x470904; continue;
 }
 0x470904 => {
  { cpu.sub32(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x470918; continue; }
  pc = 0x47090a; continue;
 }
 0x47090a => {
  { let v: u32 = 0xfffffdb8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4826dcu32); cpu.push(0x470917); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x470918; continue;
 }
 0x470918 => {
  { cpu.sub8((cpu.ebx as u8), 0x67u8); }
  if !cpu.zf { pc = 0x47092f; continue; }
  pc = 0x47091d; continue;
 }
 0x47091d => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x47092f; continue; }
  pc = 0x470921; continue;
 }
 0x470921 => {
  { let v: u32 = 0xfffffdb8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4826d4u32); cpu.push(0x47092e); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x47092f; continue;
 }
 0x47092f => {
  { cpu.sub8(cpu.r8(0xfffffdb8u32.wrapping_add(cpu.ebp)), 0x2du8); }
  if !cpu.zf { pc = 0x470945; continue; }
  pc = 0x470938; continue;
 }
 0x470938 => {
  { let v: u8 = cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)) | 0x1u8; cpu.w8(0xfffffffdu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xfffffdb9u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x470945; continue;
 }
 0x470945 => {
  { let v = cpu.edi; cpu.push(v); }
  pc = 0x470946; continue;
 }
 0x470946 => {
  cpu.push(0x47094b); f_0046d830(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x470b4d; continue;
 }
 0x470951 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x69u32); cpu.eax = v; }
  if cpu.zf { pc = 0x470a2b; continue; }
  pc = 0x47095a; continue;
 }
 0x47095a => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x5u32); cpu.eax = v; }
  if cpu.zf { pc = 0x470a01; continue; }
  pc = 0x470963; continue;
 }
 0x470963 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x4709ee; continue; }
  pc = 0x47096a; continue;
 }
 0x47096a => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x4709be; continue; }
  pc = 0x47096d; continue;
 }
 0x47096d => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x3u32); cpu.eax = v; }
  if cpu.zf { pc = 0x470773; continue; }
  pc = 0x470976; continue;
 }
 0x470976 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x470a2f; continue; }
  pc = 0x47097e; continue;
 }
 0x47097e => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x3u32); cpu.eax = v; }
  if !cpu.zf { pc = 0x470b50; continue; }
  pc = 0x470987; continue;
 }
 0x470987 => {
  { let v: u32 = 0x27u32; cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4709cc; continue;
 }
 0x470990 => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 1u32); cpu.eax = v; }
  pc = 0x470b4d; continue;
 }
 0x470999 => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x4709a6; continue; }
  pc = 0x47099d; continue;
 }
 0x47099d => {
  { let v: u32 = cpu.r32(0x482c28u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4709a6; continue;
 }
 0x4709a6 => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  pc = 0x4709a8; continue;
 }
 0x4709a8 => {
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x4709b7; continue; }
  pc = 0x4709af; continue;
 }
 0x4709af => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); }
  if cpu.zf { pc = 0x4709b7; continue; }
  pc = 0x4709b4; continue;
 }
 0x4709b4 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x4709a8; continue;
 }
 0x4709b7 => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ecx); cpu.eax = v; }
  pc = 0x470b4d; continue;
 }
 0x4709be => {
  { let v: u32 = 0x8u32; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4709c5; continue;
 }
 0x4709c5 => {
  { let v: u32 = 0x7u32; cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4709cc; continue;
 }
 0x4709cc => {
  { cpu.and8(cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x80u8); }
  { let v: u32 = 0x10u32; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x470a36; continue; }
  pc = 0x4709d9; continue;
 }
 0x4709d9 => {
  { let v: u8 = cpu.r8(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = 0x30u8; cpu.w8(0xffffffeau32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x51u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = 0x2u32; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xffffffebu32.wrapping_add(cpu.ebp), v); }
  pc = 0x470a36; continue;
 }
 0x4709ee => {
  { cpu.and8(cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x80u8); }
  { let v: u32 = 0x8u32; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x470a36; continue; }
  pc = 0x4709fb; continue;
 }
 0x4709fb => {
  { let v: u8 = cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)) | 0x2u8; cpu.w8(0xfffffffdu32.wrapping_add(cpu.ebp), v); }
  pc = 0x470a36; continue;
 }
 0x470a01 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x470a0a); f_00470d25(cpu);
  { cpu.and8(cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x20u8); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x470a1a; continue; }
  pc = 0x470a11; continue;
 }
 0x470a11 => {
  { let v: u16 = cpu.r16(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x470a1f; continue;
 }
 0x470a1a => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x470a1f; continue;
 }
 0x470a1f => {
  { let v: u32 = 0x1u32; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x470c4e; continue;
 }
 0x470a2b => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0x40u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x470a2f; continue;
 }
 0x470a2f => {
  { let v: u32 = 0xau32; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x470a36; continue;
 }
 0x470a36 => {
  { cpu.and8(cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)), 0x80u8); }
  if cpu.zf { pc = 0x470a48; continue; }
  pc = 0x470a3c; continue;
 }
 0x470a3c => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x470a45); f_00470d32(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x470a89; continue;
 }
 0x470a48 => {
  { cpu.and8(cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x20u8); }
  if cpu.zf { pc = 0x470a6f; continue; }
  pc = 0x470a4e; continue;
 }
 0x470a4e => {
  { cpu.and8(cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x40u8); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  if cpu.zf { pc = 0x470a64; continue; }
  pc = 0x470a58; continue;
 }
 0x470a58 => {
  cpu.push(0x470a5d); f_00470d25(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.eax = v; }
  pc = 0x470a61; continue;
 }
 0x470a61 => {
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  pc = 0x470a89; continue;
 }
 0x470a64 => {
  cpu.push(0x470a69); f_00470d25(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = (cpu.eax as u16) as u32; cpu.eax = v; }
  pc = 0x470a61; continue;
 }
 0x470a6f => {
  { cpu.and8(cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x40u8); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  if cpu.zf { pc = 0x470a81; continue; }
  pc = 0x470a79; continue;
 }
 0x470a79 => {
  cpu.push(0x470a7e); f_00470d25(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x470a61; continue;
 }
 0x470a81 => {
  cpu.push(0x470a86); f_00470d25(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  pc = 0x470a89; continue;
 }
 0x470a89 => {
  { cpu.and8(cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x40u8); }
  if cpu.zf { pc = 0x470aaa; continue; }
  pc = 0x470a8f; continue;
 }
 0x470a8f => {
  { cpu.and32(cpu.edx, cpu.edx); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x470aaa; continue; }
  pc = 0x470a93; continue;
 }
 0x470a93 => {
  if (cpu.sf != cpu.of) { pc = 0x470a99; continue; }
  pc = 0x470a95; continue;
 }
 0x470a95 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.cf { pc = 0x470aaa; continue; }
  pc = 0x470a99; continue;
 }
 0x470a99 => {
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.adc32(cpu.edx, 0x0u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.neg32(cpu.edx); cpu.edx = v; }
  { let v: u8 = cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)) | 0x1u8; cpu.w8(0xfffffffdu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  pc = 0x470aae; continue;
 }
 0x470aaa => {
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  pc = 0x470aae; continue;
 }
 0x470aae => {
  { cpu.and8(cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)), 0x80u8); }
  if !cpu.zf { pc = 0x470ab7; continue; }
  pc = 0x470ab4; continue;
 }
 0x470ab4 => {
  { let v: u32 = cpu.edi & 0x0u32; cpu.edi = v; }
  pc = 0x470ab7; continue;
 }
 0x470ab7 => {
  { cpu.sub32(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if (cpu.sf == cpu.of) { pc = 0x470ac6; continue; }
  pc = 0x470abd; continue;
 }
 0x470abd => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x470aca; continue;
 }
 0x470ac6 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0xfffffff7u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x470aca; continue;
 }
 0x470aca => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.edi); cpu.eax = v; }
  if !cpu.zf { pc = 0x470ad4; continue; }
  pc = 0x470ad0; continue;
 }
 0x470ad0 => {
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x470ad4; continue;
 }
 0x470ad4 => {
  { let v: u32 = 0xffffffb7u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x470ada; continue;
 }
 0x470ada => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x470aea; continue; }
  pc = 0x470ae4; continue;
 }
 0x470ae4 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.edi); cpu.eax = v; }
  if cpu.zf { pc = 0x470b25; continue; }
  pc = 0x470aea; continue;
 }
 0x470aea => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffc0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffc4u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x470afd); f_004737e0(cpu);
  { let v = cpu.r32(0xffffffc4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x30u32); cpu.ebx = v; }
  { let v = cpu.r32(0xffffffc0u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x470b0f); f_00473770(cpu);
  { cpu.sub32(cpu.ebx, 0x39u32); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x470b1b; continue; }
  pc = 0x470b18; continue;
 }
 0x470b18 => {
  { let v: u32 = cpu.ebx.wrapping_add(cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp))); cpu.ebx = v; }
  pc = 0x470b1b; continue;
 }
 0x470b1b => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x470ada; continue;
 }
 0x470b25 => {
  { let v: u32 = 0xffffffb7u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { cpu.and8(cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)), 0x2u8); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x470b50; continue; }
  pc = 0x470b37; continue;
 }
 0x470b37 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), 0x30u8); }
  if !cpu.zf { pc = 0x470b43; continue; }
  pc = 0x470b3f; continue;
 }
 0x470b3f => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x470b50; continue; }
  pc = 0x470b43; continue;
 }
 0x470b43 => {
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u8 = 0x30u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x470b4d; continue;
 }
 0x470b4d => {
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x470b50; continue;
 }
 0x470b50 => {
  { cpu.sub32(cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x470c4e; continue; }
  pc = 0x470b5a; continue;
 }
 0x470b5a => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.and8((cpu.ebx as u8), 0x40u8); }
  if cpu.zf { pc = 0x470b88; continue; }
  pc = 0x470b62; continue;
 }
 0x470b62 => {
  { cpu.and8(((cpu.ebx >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x470b6d; continue; }
  pc = 0x470b67; continue;
 }
 0x470b67 => {
  { let v: u8 = 0x2du8; cpu.w8(0xffffffeau32.wrapping_add(cpu.ebp), v); }
  pc = 0x470b81; continue;
 }
 0x470b6d => {
  { cpu.and8((cpu.ebx as u8), 0x1u8); }
  if cpu.zf { pc = 0x470b78; continue; }
  pc = 0x470b72; continue;
 }
 0x470b72 => {
  { let v: u8 = 0x2bu8; cpu.w8(0xffffffeau32.wrapping_add(cpu.ebp), v); }
  pc = 0x470b81; continue;
 }
 0x470b78 => {
  { cpu.and8((cpu.ebx as u8), 0x2u8); }
  if cpu.zf { pc = 0x470b88; continue; }
  pc = 0x470b7d; continue;
 }
 0x470b7d => {
  { let v: u8 = 0x20u8; cpu.w8(0xffffffeau32.wrapping_add(cpu.ebp), v); }
  pc = 0x470b81; continue;
 }
 0x470b81 => {
  { let v: u32 = 0x1u32; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x470b88; continue;
 }
 0x470b88 => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp))); cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.esi = v; }
  { cpu.and8((cpu.ebx as u8), 0xcu8); }
  if !cpu.zf { pc = 0x470ba8; continue; }
  pc = 0x470b96; continue;
 }
 0x470b96 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x20u32; cpu.push(v); }
  cpu.push(0x470ba5); f_00470cbc(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x470ba8; continue;
 }
 0x470ba8 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffeau32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x470bbb); f_00470ced(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.and8((cpu.ebx as u8), 0x8u8); }
  if cpu.zf { pc = 0x470bda; continue; }
  pc = 0x470bc3; continue;
 }
 0x470bc3 => {
  { cpu.and8((cpu.ebx as u8), 0x4u8); }
  if !cpu.zf { pc = 0x470bda; continue; }
  pc = 0x470bc8; continue;
 }
 0x470bc8 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x30u32; cpu.push(v); }
  cpu.push(0x470bd7); f_00470cbc(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x470bda; continue;
 }
 0x470bda => {
  { cpu.sub32(cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x470c21; continue; }
  pc = 0x470be0; continue;
 }
 0x470be0 => {
  { cpu.sub32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x470c21; continue; }
  pc = 0x470be6; continue;
 }
 0x470be6 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.eax); cpu.edi = v; }
  pc = 0x470bef; continue;
 }
 0x470bef => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffc8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  cpu.push(0x470bfe); f_004758b5(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x470c36; continue; }
  pc = 0x470c04; continue;
 }
 0x470c04 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffc8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x470c15); f_00470ced(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x470bef; continue; }
  pc = 0x470c1f; continue;
 }
 0x470c1f => {
  pc = 0x470c36; continue;
 }
 0x470c21 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x470c33); f_00470ced(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x470c36; continue;
 }
 0x470c36 => {
  { cpu.and8(cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x4u8); }
  if cpu.zf { pc = 0x470c4e; continue; }
  pc = 0x470c3c; continue;
 }
 0x470c3c => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x20u32; cpu.push(v); }
  cpu.push(0x470c4b); f_00470cbc(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x470c4e; continue;
 }
 0x470c4e => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.and8((cpu.ebx as u8), (cpu.ebx as u8)); }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x470572; continue; }
  pc = 0x470c5f; continue;
 }
 0x470c5f => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00470c87(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x470c87); }
 let mut pc: u32 = 0x470c87;
 loop { match pc {
 0x470c87 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0x4u32.wrapping_add(cpu.ecx))); cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  if cpu.sf { pc = 0x470ca0; continue; }
  pc = 0x470c92; continue;
 }
 0x470c92 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = (cpu.eax as u8) as u32; cpu.eax = v; }
  pc = 0x470cab; continue;
 }
 0x470ca0 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x470ca9); f_0047042e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x470cab; continue;
 }
 0x470cab => {
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  if !cpu.zf { pc = 0x470cb8; continue; }
  pc = 0x470cb3; continue;
 }
 0x470cb3 => {
  { let v: u32 = cpu.or32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0xffffffffu32); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x470cb8 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.eax))); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00470cbc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x470cbc); }
 let mut pc: u32 = 0x470cbc;
 loop { match pc {
 0x470cbc => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x470cea; continue; }
  pc = 0x470cc9; continue;
 }
 0x470cc9 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  pc = 0x470ccd; continue;
 }
 0x470ccd => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x470cdb); f_00470c87(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), 0xffffffffu32); }
  if cpu.zf { pc = 0x470cea; continue; }
  pc = 0x470ce3; continue;
 }
 0x470ce3 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x470ccd; continue; }
  pc = 0x470cea; continue;
 }
 0x470cea => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00470ced(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x470ced); }
 let mut pc: u32 = 0x470ced;
 loop { match pc {
 0x470ced => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x470d21; continue; }
  pc = 0x470cfb; continue;
 }
 0x470cfb => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  pc = 0x470d03; continue;
 }
 0x470d03 => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) as i8 as i32 as u32; cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x470d12); f_00470c87(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edi)), 0xffffffffu32); }
  if cpu.zf { pc = 0x470d21; continue; }
  pc = 0x470d1a; continue;
 }
 0x470d1a => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x470d03; continue; }
  pc = 0x470d21; continue;
 }
 0x470d21 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00470d25(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x470d25); }
 let mut pc: u32 = 0x470d25;
 loop { match pc {
 0x470d25 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x4u32); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00470d32(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x470d32); }
 let mut pc: u32 = 0x470d32;
 loop { match pc {
 0x470d32 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x8u32); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00470d42(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x470d42); }
 let mut pc: u32 = 0x470d42;
 loop { match pc {
 0x470d42 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x4u32); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u16 = cpu.r16(0xfffffffcu32.wrapping_add(cpu.eax)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00470d50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x470d50); }
 let mut pc: u32 = 0x470d50;
 loop { match pc {
 0x470d50 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.ecx)), 0x0u16); }
  { let v: u32 = 0x2u32.wrapping_add(cpu.ecx); cpu.eax = v; }
  if cpu.zf { pc = 0x470d67; continue; }
  pc = 0x470d5d; continue;
 }
 0x470d5d => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.and16((cpu.edx as u16), (cpu.edx as u16)); }
  if !cpu.zf { pc = 0x470d5d; continue; }
  pc = 0x470d67; continue;
 }
 0x470d67 => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00470e3a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x470e3a); }
 let mut pc: u32 = 0x470e3a;
 loop { match pc {
 0x470e3a => {
  { cpu.sub32(cpu.r32(0x48a61cu32), 0x0u32); }
  if !cpu.zf { pc = 0x470e8f; continue; }
  pc = 0x470e43; continue;
 }
 0x470e43 => {
  { let v = cpu.st(0); cpu.wf64(0xfffffd30u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.r8(0xffffff70u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.or8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x470e6d; continue; }
  pc = 0x470e53; continue;
 }
 0x470e53 => {
  { cpu.sub8((cpu.eax as u8), 0xffu8); }
  if cpu.zf { pc = 0x470e97; continue; }
  pc = 0x470e57; continue;
 }
 0x470e57 => {
  { cpu.sub8((cpu.eax as u8), 0xfeu8); }
  if cpu.zf { pc = 0x470e97; continue; }
  pc = 0x470e5b; continue;
 }
 0x470e5b => {
  { let v: u8 = cpu.or8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x470e8f; continue; }
  pc = 0x470e5f; continue;
 }
 0x470e5f => {
  { let v: u32 = (cpu.eax as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffff72u32.wrapping_add(cpu.ebp), v); }
  pc = 0x470f09; continue;
 }
 0x470e6d => {
  { let v: u16 = cpu.r16(0xffffff5cu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = cpu.and16((cpu.eax as u16), 0x20u16); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  if !cpu.zf { pc = 0x470e8f; continue; }
  pc = 0x470e7a; continue;
 }
 0x470e7a => {
  {  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v: u16 = cpu.and16((cpu.eax as u16), 0x20u16); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  if cpu.zf { pc = 0x470e8f; continue; }
  pc = 0x470e83; continue;
 }
 0x470e83 => {
  { let v: u32 = 0x8u32; cpu.w32(0xffffff72u32.wrapping_add(cpu.ebp), v); }
  pc = 0x470f09; continue;
 }
 0x470e8f => {
  { cpu.fpu_control = cpu.r16(0xffffff5cu32.wrapping_add(cpu.ebp)); }
  {  }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x470e97 => {
  { let v: u16 = cpu.r16(0xfffffd36u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.eax as u16) & 0x7ff0u16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = cpu.or16((cpu.eax as u16), (cpu.eax as u16)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  if cpu.zf { pc = 0x470eaf; continue; }
  pc = 0x470ea7; continue;
 }
 0x470ea7 => {
  { cpu.sub16((cpu.eax as u16), 0x7ff0u16); }
  if cpu.zf { pc = 0x470edd; continue; }
  pc = 0x470ead; continue;
 }
 0x470ead => {
  pc = 0x470e6d; continue;
 }
 0x470eaf => {
  { let v: u32 = 0x4u32; cpu.w32(0xffffff72u32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.rf64(0x47bf88u32); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { cpu.fscale(); }
  { let v = cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0).abs(); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x47bf78u32); cpu.fcom(a, b); cpu.fpop();  }
  {  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if !cpu.cf { pc = 0x470f09; continue; }
  pc = 0x470ed5; continue;
 }
 0x470ed5 => {
  { let v = cpu.st(0) * cpu.rf64(0x47bf98u32); cpu.set_st(0, v); }
  pc = 0x470f09; continue;
 }
 0x470edd => {
  { let v: u32 = 0x3u32; cpu.w32(0xffffff72u32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.rf64(0x47bf80u32); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { cpu.fscale(); }
  { let v = cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0).abs(); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x47bf70u32); cpu.fcom(a, b); cpu.fpop();  }
  {  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if (cpu.cf || cpu.zf) { pc = 0x470f09; continue; }
  pc = 0x470f03; continue;
 }
 0x470f03 => {
  { let v = cpu.st(0) * cpu.rf64(0x47bf90u32); cpu.set_st(0, v); }
  pc = 0x470f09; continue;
 }
 0x470f09 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffff6cu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffff76u32.wrapping_add(cpu.ebp), v); }
  { cpu.and8(cpu.r8(0xfffffd38u32.wrapping_add(cpu.ebp)), 0x1u8); }
  if !cpu.zf { pc = 0x470f3b; continue; }
  pc = 0x470f21; continue;
 }
 0x470f21 => {
  { cpu.df = false; }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.esi = v; }
  { let v: u32 = 0xffffff7au32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { cpu.movs(4, false); }
  { cpu.movs(4, false); }
  { cpu.sub8(cpu.r8(0xcu32.wrapping_add(cpu.ebx)), 0x1u8); }
  if cpu.zf { pc = 0x470f3b; continue; }
  pc = 0x470f33; continue;
 }
 0x470f33 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebp); cpu.esi = v; }
  { let v: u32 = 0xffffff82u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { cpu.movs(4, false); }
  { cpu.movs(4, false); }
  pc = 0x470f3b; continue;
 }
 0x470f3b => {
  { let v = cpu.st(0); cpu.wf64(0xffffff8au32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u32 = 0xffffff72u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = 0xffffff5cu32.wrapping_add(cpu.ebp); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffff6cu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u8 = cpu.r8(0xeu32.wrapping_add(cpu.ebx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = (cpu.eax as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x470f5e); f_004757b9(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v = cpu.rf64(0xffffff8au32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  pc = 0x470e8f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004717e6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4717e6); }
 let mut pc: u32 = 0x4717e6;
 loop { match pc {
 0x4717e6 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x16u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax ^ 0x700u32; cpu.eax = v; }
  { cpu.and32(cpu.eax, 0x700u32); }
  if !cpu.zf { pc = 0x471980; continue; }
  pc = 0x4717fd; continue;
 }
 0x4717fd => {
  { let v: u32 = cpu.shr32(cpu.eax, 11u32); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xfu32; cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x482c4cu32.wrapping_add(cpu.eax)), 0x0u8); }
  if cpu.zf { pc = 0x471980; continue; }
  pc = 0x471810; continue;
 }
 0x471810 => {
  { let v: u32 = cpu.r32(0x16u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x7fff0000u32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x7fff0000u32); }
  if cpu.zf { pc = 0x471980; continue; }
  pc = 0x471824; continue;
 }
 0x471824 => {
  { let v: u32 = cpu.r32(0x2eu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, 0x7fff0000u32); cpu.eax = v; }
  if cpu.zf { pc = 0x471980; continue; }
  pc = 0x471833; continue;
 }
 0x471833 => {
  { cpu.sub32(cpu.eax, 0x7fff0000u32); }
  if cpu.zf { pc = 0x471980; continue; }
  pc = 0x47183e; continue;
 }
 0x47183e => {
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x471980; continue; }
  pc = 0x47184a; continue;
 }
 0x47184a => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x471980; continue; }
  pc = 0x471856; continue;
 }
 0x471856 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x7fffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x3fu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx & 0x7fffu32; cpu.ebx = v; }
  { let v: u32 = cpu.sub32(cpu.ebx, cpu.eax); cpu.ebx = v; }
  if (!cpu.cf && !cpu.zf) { pc = 0x4718ce; continue; }
  pc = 0x471870; continue;
 }
 0x471870 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x7fffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0xau32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx & 0x7fffu32; cpu.ebx = v; }
  { let v: u32 = cpu.sub32(cpu.ebx, cpu.eax); cpu.ebx = v; }
  if cpu.sf { pc = 0x471980; continue; }
  pc = 0x47188e; continue;
 }
 0x47188e => {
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
  pc = 0x471870; continue;
 }
 0x4718ce => {
  { cpu.and32(cpu.edx, 0x2u32); }
  if !cpu.zf { pc = 0x4718de; continue; }
  pc = 0x4718d6; continue;
 }
 0x4718d6 => {
  { let v = cpu.rf80(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf80(0x1cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x4718de; continue;
 }
 0x4718de => {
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
  pc = 0x471938; continue;
 }
 0x471938 => {
  { let a = cpu.st(0); let b = cpu.st(1); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v: u32 = cpu.and32(cpu.eax, 0x100u32); cpu.eax = v; }
  if !cpu.zf { pc = 0x471945; continue; }
  pc = 0x471943; continue;
 }
 0x471943 => {
  { let v = cpu.st(0) - cpu.st(1); cpu.set_st(0, v); }
  pc = 0x471945; continue;
 }
 0x471945 => {
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0) * cpu.rf64(0x482c7cu32); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v: u32 = cpu.sub32(cpu.ecx, 0x1u32); cpu.ecx = v; }
  if !cpu.zf { pc = 0x471938; continue; }
  pc = 0x471954; continue;
 }
 0x471954 => {
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.st(0); cpu.wf80(0x28u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf80(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.rf80(0x482c84u32); cpu.fpush(v); }
  { cpu.fprem(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf80(0x28u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { cpu.fpu_control = cpu.r16(0x34u32.wrapping_add(cpu.esp)); }
  { let v: u32 = cpu.and32(cpu.ebx, 0x8000u32); cpu.ebx = v; }
  if cpu.zf { pc = 0x47198a; continue; }
  pc = 0x47197c; continue;
 }
 0x47197c => {
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  pc = 0x47198a; continue;
 }
 0x471980 => {
  { let v = cpu.rf80(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.rf80(0x28u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { cpu.fprem(); }
  pc = 0x47198a; continue;
 }
 0x47198a => {
  { cpu.and32(cpu.edx, 0x3u32); }
  if cpu.zf { pc = 0x4719e8; continue; }
  pc = 0x471992; continue;
 }
 0x471992 => {
  { let v = cpu.fstatus(); cpu.w16(0x3cu32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.edx, 0x1u32); }
  if cpu.zf { pc = 0x4719bd; continue; }
  pc = 0x47199e; continue;
 }
 0x47199e => {
  { let v = cpu.fpu_control; cpu.w16(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax | 0x300u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { cpu.fpu_control = cpu.r16(0x38u32.wrapping_add(cpu.esp)); }
  { let v = cpu.st(0) * cpu.rf64(0x482c6cu32); cpu.set_st(0, v); }
  { cpu.fpu_control = cpu.r16(0x34u32.wrapping_add(cpu.esp)); }
  pc = 0x4719bd; continue;
 }
 0x4719bd => {
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf80(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v: u32 = cpu.eax & 0x4300u32; cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x1cu32); cpu.esp = v; }
  cpu.unimplemented(0x4719d3, "Fnstenv");
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)) & 0xbcffu32; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)) | cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  cpu.unimplemented(0x4719e2, "Fldenv");
  { let v: u32 = cpu.add32(cpu.esp, 0x1cu32); cpu.esp = v; }
  pc = 0x4719e8; continue;
 }
 0x4719e8 => {
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004719ec(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4719ec); }
 let mut pc: u32 = 0x4719ec;
 loop { match pc {
 0x4719ec => {
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x30u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf80(0x18u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x6u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, 0x7fff0000u32); }
  if cpu.zf { pc = 0x471a0e; continue; }
  pc = 0x471a04; continue;
 }
 0x471a04 => {
  cpu.push(0x471a09); f_004717e6(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x30u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x471a0e => {
  { let v = cpu.rf80(0x0u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.rf80(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.r32(0x4u32.wrapping_add(cpu.esp))); cpu.eax = v; }
  if cpu.zf { pc = 0x471a97; continue; }
  pc = 0x471a1e; continue;
 }
 0x471a1e => {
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
  if (!cpu.cf && !cpu.zf) { pc = 0x471a69; continue; }
  pc = 0x471a51; continue;
 }
 0x471a51 => {
  { let v: u32 = cpu.edx | 0x1u32; cpu.edx = v; }
  { let v = cpu.st(0) * cpu.rf64(0x482c64u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf80(0x18u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0) * cpu.rf64(0x482c64u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x471a89; continue;
 }
 0x471a69 => {
  { let v = cpu.fpu_control; cpu.w16(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax | 0x300u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { cpu.fpu_control = cpu.r16(0x28u32.wrapping_add(cpu.esp)); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.st(0) * cpu.rf64(0x482c64u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x471a89; continue;
 }
 0x471a89 => {
  { cpu.fpu_control = cpu.r16(0x24u32.wrapping_add(cpu.esp)); }
  cpu.push(0x471a92); f_004717e6(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x30u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x471a97 => {
  { cpu.fprem(); }
  { let v: u32 = cpu.add32(cpu.esp, 0x30u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00471f77(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x471f77); }
 let mut pc: u32 = 0x471f77;
 loop { match pc {
 0x471f77 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x479610u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if !cpu.cf { pc = 0x471f94; continue; }
  pc = 0x471f92; continue;
 }
 0x471f92 => {
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  pc = 0x471f94; continue;
 }
 0x471f94 => {
  { let v = cpu.st(0); cpu.wf64(0xfffffff8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u32 = 0x7ff00000u32; cpu.eax = v; }
  { let v: u32 = 0xfff00000u32; cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.ebp)), cpu.eax); }
  if !cpu.zf { pc = 0x471fda; continue; }
  pc = 0x471fa6; continue;
 }
 0x471fa6 => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), cpu.edx); }
  if !cpu.zf { pc = 0x472002; continue; }
  pc = 0x471fab; continue;
 }
 0x471fab => {
  { let v = cpu.rf64(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x479690u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if (!cpu.cf && !cpu.zf) { pc = 0x47201e; continue; }
  pc = 0x471fb9; continue;
 }
 0x471fb9 => {
  { let v = cpu.rf64(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x479690u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if cpu.cf { pc = 0x472034; continue; }
  pc = 0x471fc7; continue;
 }
 0x471fc7 => {
  { let v = cpu.rf64(0x482b18u32); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  pc = 0x4720a2; continue;
 }
 0x471fda => {
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.ebp)), cpu.ecx); }
  if !cpu.zf { pc = 0x472002; continue; }
  pc = 0x471fdf; continue;
 }
 0x471fdf => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), cpu.edx); }
  if !cpu.zf { pc = 0x472002; continue; }
  pc = 0x471fe4; continue;
 }
 0x471fe4 => {
  { let v = cpu.rf64(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x479690u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if (!cpu.cf && !cpu.zf) { pc = 0x472034; continue; }
  pc = 0x471ff2; continue;
 }
 0x471ff2 => {
  { let v = cpu.rf64(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x479690u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if !cpu.cf { pc = 0x471fc7; continue; }
  pc = 0x472000; continue;
 }
 0x472000 => {
  pc = 0x47201e; continue;
 }
 0x472002 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), cpu.eax); }
  if !cpu.zf { pc = 0x472038; continue; }
  pc = 0x472007; continue;
 }
 0x472007 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), cpu.edx); }
  if !cpu.zf { pc = 0x4720a2; continue; }
  pc = 0x472010; continue;
 }
 0x472010 => {
  { let v = cpu.rf64(0x10u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x479610u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if (cpu.cf || cpu.zf) { pc = 0x472026; continue; }
  pc = 0x47201e; continue;
 }
 0x47201e => {
  { let v = cpu.rf64(0x482b10u32); cpu.fpush(v); }
  pc = 0x47209d; continue;
 }
 0x472026 => {
  { let v = cpu.rf64(0x10u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x479610u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if !cpu.cf { pc = 0x47209b; continue; }
  pc = 0x472034; continue;
 }
 0x472034 => {
  { cpu.fpush(0.0); }
  pc = 0x47209d; continue;
 }
 0x472038 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), cpu.ecx); }
  if !cpu.zf { pc = 0x4720a2; continue; }
  pc = 0x47203d; continue;
 }
 0x47203d => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), cpu.edx); }
  if !cpu.zf { pc = 0x4720a2; continue; }
  pc = 0x472042; continue;
 }
 0x472042 => {
  { let v = cpu.rf64(0x10u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x47204f); f_004720a7(cpu);
  { let v = cpu.rf64(0x10u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x479610u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if (cpu.cf || cpu.zf) { pc = 0x472076; continue; }
  pc = 0x472061; continue;
 }
 0x472061 => {
  { let v = cpu.rf64(0x482b10u32); cpu.fpush(v); }
  { cpu.sub32(cpu.ecx, 0x1u32); }
  if !cpu.zf { pc = 0x47206e; continue; }
  pc = 0x47206c; continue;
 }
 0x47206c => {
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  pc = 0x47206e; continue;
 }
 0x47206e => {
  { let v = cpu.st(0); cpu.wf64(0x10u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf64(0x10u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  pc = 0x47209d; continue;
 }
 0x472076 => {
  { let v = cpu.rf64(0x10u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x479610u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if !cpu.cf { pc = 0x47209b; continue; }
  pc = 0x472084; continue;
 }
 0x472084 => {
  { cpu.sub32(cpu.ecx, 0x1u32); }
  if !cpu.zf { pc = 0x472091; continue; }
  pc = 0x472089; continue;
 }
 0x472089 => {
  { let v = cpu.rf64(0x482b30u32); cpu.fpush(v); }
  pc = 0x472093; continue;
 }
 0x472091 => {
  { cpu.fpush(0.0); }
  pc = 0x472093; continue;
 }
 0x472093 => {
  { let v = cpu.st(0); cpu.wf64(0x10u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf64(0x10u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  pc = 0x47209d; continue;
 }
 0x47209b => {
  { cpu.fpush(1.0); }
  pc = 0x47209d; continue;
 }
 0x47209d => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  pc = 0x4720a2; continue;
 }
 0x4720a2 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004720a7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4720a7); }
 let mut pc: u32 = 0x4720a7;
 loop { match pc {
 0x4720a7 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x4720b9); f_0046b0cf(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and8((cpu.eax as u8), 0x90u8); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x472108; continue; }
  pc = 0x4720bf; continue;
 }
 0x4720bf => {
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x4720cc); f_00472bbd(cpu);
  { let v = cpu.st(0); cpu.wf64(0xfffffff8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf64(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if !cpu.zf { pc = 0x472108; continue; }
  pc = 0x4720dc; continue;
 }
 0x4720dc => {
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(0) / cpu.rf64(0x47bfa0u32); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf64(0x8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x4720f5); f_00472bbd(cpu);
  { let a = cpu.st(0); let b = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if !cpu.zf { pc = 0x472103; continue; }
  pc = 0x4720ff; continue;
 }
 0x4720ff => {
  { let v = 0x2u32; cpu.push(v); }
  pc = 0x472105; continue;
 }
 0x472103 => {
  { let v = 0x1u32; cpu.push(v); }
  pc = 0x472105; continue;
 }
 0x472105 => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x472108 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0047210c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x47210c); }
 let mut pc: u32 = 0x47210c;
 loop { match pc {
 0x47210c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x1c4u32); cpu.esp = v; }
  { let v: u8 = cpu.r8(0xffffffebu32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0xffffffebu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffccu32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x472b12; continue; }
  pc = 0x472131; continue;
 }
 0x472131 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  pc = 0x47213b; continue;
 }
 0x472136 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x47213b; continue;
 }
 0x47213b => {
  { cpu.sub32(cpu.r32(0x482accu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x472153; continue; }
  pc = 0x472144; continue;
 }
 0x472144 => {
  { let v: u32 = (cpu.eax as u8) as u32; cpu.eax = v; }
  { let v = 0x8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x47214f); f_0046f424(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x472162; continue;
 }
 0x472153 => {
  { let v: u32 = cpu.r32(0x4828c0u32); cpu.ecx = v; }
  { let v: u32 = (cpu.eax as u8) as u32; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x8u32; cpu.eax = v; }
  pc = 0x472162; continue;
 }
 0x472162 => {
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x47219c; continue; }
  pc = 0x472166; continue;
 }
 0x472166 => {
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x472174); f_00472b99(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x47217c); f_00472b82(cpu);
  { let v: u32 = cpu.r8(0x1u32.wrapping_add(cpu.esi)) as u32; cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x472187); f_0046ccdc(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x47218a; continue;
 }
 0x47218a => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x47219c; continue; }
  pc = 0x47218e; continue;
 }
 0x47218e => {
  { let v: u32 = cpu.r8(0x1u32.wrapping_add(cpu.esi)) as u32; cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x472199); f_0046ccdc(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x47218a; continue;
 }
 0x47219c => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.esi)), 0x25u8); }
  if !cpu.zf { pc = 0x472a7e; continue; }
  pc = 0x4721a5; continue;
 }
 0x4721a5 => {
  { let v: u8 = cpu.r8(0xffffffcbu32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0xffffffcbu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.r8(0xffffffe8u32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.r8(0xffffffe9u32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0xffffffe9u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.r8(0xfffffff2u32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0xfffffff2u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.r8(0xfffffff1u32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0xfffffff1u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.r8(0xffffffeau32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0xffffffeau32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u8 = cpu.r8(0xfffffffbu32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0xfffffffbu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0x1u8; cpu.w8(0xfffffff3u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffd0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4721d3; continue;
 }
 0x4721d3 => {
  { let v: u32 = cpu.r8(0x1u32.wrapping_add(cpu.esi)) as u32; cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x482accu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4721f0; continue; }
  pc = 0x4721e1; continue;
 }
 0x4721e1 => {
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4721ec); f_0046f424(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4721ff; continue;
 }
 0x4721f0 => {
  { let v: u32 = cpu.r32(0x4828c0u32); cpu.ecx = v; }
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x4u32; cpu.eax = v; }
  pc = 0x4721ff; continue;
 }
 0x4721ff => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x472215; continue; }
  pc = 0x472203; continue;
 }
 0x472203 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0xffffffd0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x47227a; continue;
 }
 0x472215 => {
  { cpu.sub32(cpu.ebx, 0x4eu32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x472258; continue; }
  pc = 0x47221a; continue;
 }
 0x47221a => {
  if cpu.zf { pc = 0x47227a; continue; }
  pc = 0x47221c; continue;
 }
 0x47221c => {
  { cpu.sub32(cpu.ebx, 0x2au32); }
  if cpu.zf { pc = 0x472253; continue; }
  pc = 0x472221; continue;
 }
 0x472221 => {
  { cpu.sub32(cpu.ebx, 0x46u32); }
  if cpu.zf { pc = 0x47227a; continue; }
  pc = 0x472226; continue;
 }
 0x472226 => {
  { cpu.sub32(cpu.ebx, 0x49u32); }
  if cpu.zf { pc = 0x472235; continue; }
  pc = 0x47222b; continue;
 }
 0x47222b => {
  { cpu.sub32(cpu.ebx, 0x4cu32); }
  if !cpu.zf { pc = 0x472267; continue; }
  pc = 0x472230; continue;
 }
 0x472230 => {
  { let v: u8 = cpu.inc8(cpu.r8(0xfffffff3u32.wrapping_add(cpu.ebp))); cpu.w8(0xfffffff3u32.wrapping_add(cpu.ebp), v); }
  pc = 0x47227a; continue;
 }
 0x472235 => {
  { cpu.sub8(cpu.r8(0x1u32.wrapping_add(cpu.esi)), 0x36u8); }
  if !cpu.zf { pc = 0x472267; continue; }
  pc = 0x47223b; continue;
 }
 0x47223b => {
  { cpu.sub8(cpu.r8(0x2u32.wrapping_add(cpu.esi)), 0x34u8); }
  { let v: u32 = 0x2u32.wrapping_add(cpu.esi); cpu.eax = v; }
  if !cpu.zf { pc = 0x472267; continue; }
  pc = 0x472244; continue;
 }
 0x472244 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffd0u32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffd0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x47227a; continue;
 }
 0x472253 => {
  { let v: u8 = cpu.inc8(cpu.r8(0xfffffff2u32.wrapping_add(cpu.ebp))); cpu.w8(0xfffffff2u32.wrapping_add(cpu.ebp), v); }
  pc = 0x47227a; continue;
 }
 0x472258 => {
  { cpu.sub32(cpu.ebx, 0x68u32); }
  if cpu.zf { pc = 0x472274; continue; }
  pc = 0x47225d; continue;
 }
 0x47225d => {
  { cpu.sub32(cpu.ebx, 0x6cu32); }
  if cpu.zf { pc = 0x47226c; continue; }
  pc = 0x472262; continue;
 }
 0x472262 => {
  { cpu.sub32(cpu.ebx, 0x77u32); }
  if cpu.zf { pc = 0x47226f; continue; }
  pc = 0x472267; continue;
 }
 0x472267 => {
  { let v: u8 = cpu.inc8(cpu.r8(0xfffffff1u32.wrapping_add(cpu.ebp))); cpu.w8(0xfffffff1u32.wrapping_add(cpu.ebp), v); }
  pc = 0x47227a; continue;
 }
 0x47226c => {
  { let v: u8 = cpu.inc8(cpu.r8(0xfffffff3u32.wrapping_add(cpu.ebp))); cpu.w8(0xfffffff3u32.wrapping_add(cpu.ebp), v); }
  pc = 0x47226f; continue;
 }
 0x47226f => {
  { let v: u8 = cpu.inc8(cpu.r8(0xfffffffbu32.wrapping_add(cpu.ebp))); cpu.w8(0xfffffffbu32.wrapping_add(cpu.ebp), v); }
  pc = 0x47227a; continue;
 }
 0x472274 => {
  { let v: u8 = cpu.dec8(cpu.r8(0xfffffff3u32.wrapping_add(cpu.ebp))); cpu.w8(0xfffffff3u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.dec8(cpu.r8(0xfffffffbu32.wrapping_add(cpu.ebp))); cpu.w8(0xfffffffbu32.wrapping_add(cpu.ebp), v); }
  pc = 0x47227a; continue;
 }
 0x47227a => {
  { cpu.sub8(cpu.r8(0xfffffff1u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if cpu.zf { pc = 0x4721d3; continue; }
  pc = 0x472284; continue;
 }
 0x472284 => {
  { cpu.sub8(cpu.r8(0xfffffff2u32.wrapping_add(cpu.ebp)), 0x0u8); }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x47229f; continue; }
  pc = 0x47228d; continue;
 }
 0x47228d => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffbcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x47229f; continue;
 }
 0x47229f => {
  { let v: u8 = cpu.r8(0xfffffff1u32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0xfffffff1u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub8(cpu.r8(0xfffffffbu32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x4722bd; continue; }
  pc = 0x4722a9; continue;
 }
 0x4722a9 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0x53u8); }
  if cpu.zf { pc = 0x4722b9; continue; }
  pc = 0x4722af; continue;
 }
 0x4722af => {
  { cpu.sub8((cpu.eax as u8), 0x43u8); }
  if cpu.zf { pc = 0x4722b9; continue; }
  pc = 0x4722b3; continue;
 }
 0x4722b3 => {
  { let v: u8 = cpu.r8(0xfffffffbu32.wrapping_add(cpu.ebp)) | 0xffu8; cpu.w8(0xfffffffbu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4722bd; continue;
 }
 0x4722b9 => {
  { let v: u8 = 0x1u8; cpu.w8(0xfffffffbu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4722bd; continue;
 }
 0x4722bd => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.ebx)) as u32; cpu.esi = v; }
  { let v: u32 = cpu.esi | 0x20u32; cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x6eu32); }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffc4u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x4722f6; continue; }
  pc = 0x4722ce; continue;
 }
 0x4722ce => {
  { cpu.sub32(cpu.esi, 0x63u32); }
  if cpu.zf { pc = 0x4722e7; continue; }
  pc = 0x4722d3; continue;
 }
 0x4722d3 => {
  { cpu.sub32(cpu.esi, 0x7bu32); }
  if cpu.zf { pc = 0x4722e7; continue; }
  pc = 0x4722d8; continue;
 }
 0x4722d8 => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4722e4); f_00472b99(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4722f2; continue;
 }
 0x4722e7 => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x4722f2); f_00472b68(cpu);
  pc = 0x4722f2; continue;
 }
 0x4722f2 => {
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4722f6; continue;
 }
 0x4722f6 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub32(cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)), cpu.eax); }
  if cpu.zf { pc = 0x472306; continue; }
  pc = 0x4722fd; continue;
 }
 0x4722fd => {
  { cpu.sub32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)), cpu.eax); }
  if cpu.zf { pc = 0x472ae2; continue; }
  pc = 0x472306; continue;
 }
 0x472306 => {
  { cpu.sub32(cpu.esi, 0x6fu32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x47256d; continue; }
  pc = 0x47230f; continue;
 }
 0x47230f => {
  if cpu.zf { pc = 0x47281f; continue; }
  pc = 0x472315; continue;
 }
 0x472315 => {
  { cpu.sub32(cpu.esi, 0x63u32); }
  if cpu.zf { pc = 0x47254a; continue; }
  pc = 0x47231e; continue;
 }
 0x47231e => {
  { cpu.sub32(cpu.esi, 0x64u32); }
  if cpu.zf { pc = 0x47281f; continue; }
  pc = 0x472327; continue;
 }
 0x472327 => {
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x472597; continue; }
  pc = 0x47232d; continue;
 }
 0x47232d => {
  { cpu.sub32(cpu.esi, 0x67u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x47236a; continue; }
  pc = 0x472332; continue;
 }
 0x472332 => {
  { cpu.sub32(cpu.esi, 0x69u32); }
  if cpu.zf { pc = 0x472352; continue; }
  pc = 0x472337; continue;
 }
 0x472337 => {
  { cpu.sub32(cpu.esi, 0x6eu32); }
  if !cpu.zf { pc = 0x472597; continue; }
  pc = 0x472340; continue;
 }
 0x472340 => {
  { cpu.sub8(cpu.r8(0xfffffff2u32.wrapping_add(cpu.ebp)), 0x0u8); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  if cpu.zf { pc = 0x472a4d; continue; }
  pc = 0x47234d; continue;
 }
 0x47234d => {
  pc = 0x472a73; continue;
 }
 0x472352 => {
  { let v = 0x64u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x472355; continue;
 }
 0x472355 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0x2du32); }
  if !cpu.zf { pc = 0x4725df; continue; }
  pc = 0x472361; continue;
 }
 0x472361 => {
  { let v: u8 = 0x1u8; cpu.w8(0xffffffe9u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4725e4; continue;
 }
 0x47236a => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = 0xfffffe3cu32.wrapping_add(cpu.ebp); cpu.esi = v; }
  { cpu.sub32(cpu.ebx, 0x2du32); }
  if !cpu.zf { pc = 0x472386; continue; }
  pc = 0x472378; continue;
 }
 0x472378 => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0xfffffe3cu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xfffffe3du32.wrapping_add(cpu.ebp); cpu.esi = v; }
  pc = 0x47238b; continue;
 }
 0x472386 => {
  { cpu.sub32(cpu.ebx, 0x2bu32); }
  if !cpu.zf { pc = 0x4723a2; continue; }
  pc = 0x47238b; continue;
 }
 0x47238b => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x47239a); f_00472b68(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4723a5; continue;
 }
 0x4723a2 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  pc = 0x4723a5; continue;
 }
 0x4723a5 => {
  { cpu.sub32(cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x4723b4; continue; }
  pc = 0x4723ab; continue;
 }
 0x4723ab => {
  { cpu.sub32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)), 0x15du32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4723bb; continue; }
  pc = 0x4723b4; continue;
 }
 0x4723b4 => {
  { let v: u32 = 0x15du32; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4723bb; continue;
 }
 0x4723bb => {
  { cpu.sub32(cpu.r32(0x482accu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4723d0; continue; }
  pc = 0x4723c4; continue;
 }
 0x4723c4 => {
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4723cc); f_0046f424(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4723db; continue;
 }
 0x4723d0 => {
  { let v: u32 = cpu.r32(0x4828c0u32); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x4u32; cpu.eax = v; }
  pc = 0x4723db; continue;
 }
 0x4723db => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x472400; continue; }
  pc = 0x4723df; continue;
 }
 0x4723df => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x472400; continue; }
  pc = 0x4723e9; continue;
 }
 0x4723e9 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x4723f8); f_00472b68(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4723bb; continue;
 }
 0x472400 => {
  { cpu.sub8(cpu.r8(0x482ad0u32), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x47246e; continue; }
  pc = 0x472408; continue;
 }
 0x472408 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x47246e; continue; }
  pc = 0x472412; continue;
 }
 0x472412 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x47241b); f_00472b68(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u8 = cpu.r8(0x482ad0u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x472429; continue;
 }
 0x472429 => {
  { cpu.sub32(cpu.r32(0x482accu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x47243e; continue; }
  pc = 0x472432; continue;
 }
 0x472432 => {
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x47243a); f_0046f424(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x472449; continue;
 }
 0x47243e => {
  { let v: u32 = cpu.r32(0x4828c0u32); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x4u32; cpu.eax = v; }
  pc = 0x472449; continue;
 }
 0x472449 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x47246e; continue; }
  pc = 0x47244d; continue;
 }
 0x47244d => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x47246e; continue; }
  pc = 0x472457; continue;
 }
 0x472457 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x472466); f_00472b68(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x472429; continue;
 }
 0x47246e => {
  { cpu.sub32(cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x472506; continue; }
  pc = 0x472478; continue;
 }
 0x472478 => {
  { cpu.sub32(cpu.ebx, 0x65u32); }
  if cpu.zf { pc = 0x472486; continue; }
  pc = 0x47247d; continue;
 }
 0x47247d => {
  { cpu.sub32(cpu.ebx, 0x45u32); }
  if !cpu.zf { pc = 0x472506; continue; }
  pc = 0x472486; continue;
 }
 0x472486 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x472506; continue; }
  pc = 0x472490; continue;
 }
 0x472490 => {
  { let v: u8 = 0x65u8; cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x47249d); f_00472b68(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub32(cpu.ebx, 0x2du32); }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x4724ad; continue; }
  pc = 0x4724a8; continue;
 }
 0x4724a8 => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x4724b2; continue;
 }
 0x4724ad => {
  { cpu.sub32(cpu.ebx, 0x2bu32); }
  if !cpu.zf { pc = 0x4724d0; continue; }
  pc = 0x4724b2; continue;
 }
 0x4724b2 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4724c1; continue; }
  pc = 0x4724bc; continue;
 }
 0x4724bc => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)) & cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4724d0; continue;
 }
 0x4724c1 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x4724ca); f_00472b68(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4724d0; continue;
 }
 0x4724d0 => {
  { cpu.sub32(cpu.r32(0x482accu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4724e5; continue; }
  pc = 0x4724d9; continue;
 }
 0x4724d9 => {
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4724e1); f_0046f424(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4724f0; continue;
 }
 0x4724e5 => {
  { let v: u32 = cpu.r32(0x4828c0u32); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x4u32; cpu.eax = v; }
  pc = 0x4724f0; continue;
 }
 0x4724f0 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x472506; continue; }
  pc = 0x4724f4; continue;
 }
 0x4724f4 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x472506; continue; }
  pc = 0x4724fe; continue;
 }
 0x4724fe => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x4724c1; continue;
 }
 0x472506 => {
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x472510); f_00472b82(cpu);
  { cpu.sub32(cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)), 0x0u32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x472b12; continue; }
  pc = 0x47251c; continue;
 }
 0x47251c => {
  { cpu.sub8(cpu.r8(0xfffffff2u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x472a73; continue; }
  pc = 0x472526; continue;
 }
 0x472526 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffccu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) & 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0xfffffe3cu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r8(0xfffffff3u32.wrapping_add(cpu.ebp)) as i8 as i32 as u32; cpu.eax = v; }
  { let v = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4826d8u32); cpu.push(0x472542); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x472a73; continue;
 }
 0x47254a => {
  { cpu.sub32(cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)), cpu.eax); }
  if !cpu.zf { pc = 0x472559; continue; }
  pc = 0x47254f; continue;
 }
 0x47254f => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x1u32; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x472559; continue;
 }
 0x472559 => {
  { cpu.sub8(cpu.r8(0xfffffffbu32.wrapping_add(cpu.ebp)), 0x0u8); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x472563; continue; }
  pc = 0x47255f; continue;
 }
 0x47255f => {
  { let v: u8 = 0x1u8; cpu.w8(0xffffffeau32.wrapping_add(cpu.ebp), v); }
  pc = 0x472563; continue;
 }
 0x472563 => {
  { let v: u32 = 0x482df4u32; cpu.edi = v; }
  pc = 0x472678; continue;
 }
 0x47256d => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, 0x70u32); cpu.eax = v; }
  if cpu.zf { pc = 0x47281b; continue; }
  pc = 0x472578; continue;
 }
 0x472578 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x3u32); cpu.eax = v; }
  if cpu.zf { pc = 0x472669; continue; }
  pc = 0x472581; continue;
 }
 0x472581 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x47281f; continue; }
  pc = 0x472589; continue;
 }
 0x472589 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x3u32); cpu.eax = v; }
  if cpu.zf { pc = 0x472355; continue; }
  pc = 0x472592; continue;
 }
 0x472592 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x3u32); cpu.eax = v; }
  if cpu.zf { pc = 0x4725bb; continue; }
  pc = 0x472597; continue;
 }
 0x472597 => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.ebx)) as u32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp))); }
  if !cpu.zf { pc = 0x472ae2; continue; }
  pc = 0x4725a3; continue;
 }
 0x4725a3 => {
  { let v: u8 = cpu.dec8(cpu.r8(0xffffffebu32.wrapping_add(cpu.ebp))); cpu.w8(0xffffffebu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub8(cpu.r8(0xfffffff2u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x472a73; continue; }
  pc = 0x4725b0; continue;
 }
 0x4725b0 => {
  { let v: u32 = cpu.r32(0xffffffbcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  pc = 0x472a73; continue;
 }
 0x4725bb => {
  { cpu.sub8(cpu.r8(0xfffffffbu32.wrapping_add(cpu.ebp)), 0x0u8); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4725c5; continue; }
  pc = 0x4725c1; continue;
 }
 0x4725c1 => {
  { let v: u8 = 0x1u8; cpu.w8(0xffffffeau32.wrapping_add(cpu.ebp), v); }
  pc = 0x4725c5; continue;
 }
 0x4725c5 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edi)), 0x5eu8); }
  if !cpu.zf { pc = 0x47267c; continue; }
  pc = 0x4725d5; continue;
 }
 0x4725d5 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.eax); cpu.edi = v; }
  pc = 0x472678; continue;
 }
 0x4725df => {
  { cpu.sub32(cpu.ebx, 0x2bu32); }
  if !cpu.zf { pc = 0x472606; continue; }
  pc = 0x4725e4; continue;
 }
 0x4725e4 => {
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x4725f5; continue; }
  pc = 0x4725e9; continue;
 }
 0x4725e9 => {
  { cpu.sub32(cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x4725f5; continue; }
  pc = 0x4725ef; continue;
 }
 0x4725ef => {
  { let v: u8 = 0x1u8; cpu.w8(0xfffffff1u32.wrapping_add(cpu.ebp), v); }
  pc = 0x472606; continue;
 }
 0x4725f5 => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x472600); f_00472b68(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x472606; continue;
 }
 0x472606 => {
  { cpu.sub32(cpu.ebx, 0x30u32); }
  if !cpu.zf { pc = 0x472854; continue; }
  pc = 0x47260f; continue;
 }
 0x47260f => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x47261a); f_00472b68(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub8((cpu.ebx as u8), 0x78u8); }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x472654; continue; }
  pc = 0x472625; continue;
 }
 0x472625 => {
  { cpu.sub8((cpu.ebx as u8), 0x58u8); }
  if cpu.zf { pc = 0x472654; continue; }
  pc = 0x47262a; continue;
 }
 0x47262a => {
  { cpu.sub32(cpu.esi, 0x78u32); }
  { let v: u32 = 0x1u32; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x47263e; continue; }
  pc = 0x472636; continue;
 }
 0x472636 => {
  { let v = 0x6fu32; cpu.push(v); }
  pc = 0x472638; continue;
 }
 0x472638 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x472854; continue;
 }
 0x47263e => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x47264a); f_00472b82(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = 0x30u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x472851; continue;
 }
 0x472654 => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x47265f); f_00472b68(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v = 0x78u32; cpu.push(v); }
  pc = 0x472638; continue;
 }
 0x472669 => {
  { cpu.sub8(cpu.r8(0xfffffffbu32.wrapping_add(cpu.ebp)), 0x0u8); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x472673; continue; }
  pc = 0x47266f; continue;
 }
 0x47266f => {
  { let v: u8 = 0x1u8; cpu.w8(0xffffffeau32.wrapping_add(cpu.ebp), v); }
  pc = 0x472673; continue;
 }
 0x472673 => {
  { let v: u32 = 0x482decu32; cpu.edi = v; }
  pc = 0x472678; continue;
 }
 0x472678 => {
  { let v: u8 = cpu.r8(0xffffffe8u32.wrapping_add(cpu.ebp)) | 0xffu8; cpu.w8(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x47267c; continue;
 }
 0x47267c => {
  { let v = 0x20u32; cpu.push(v); }
  { let v: u32 = 0xffffff9cu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x472689); f_00474580(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.r32(0xffffffc4u32.wrapping_add(cpu.ebp)), 0x7bu32); }
  if !cpu.zf { pc = 0x4726a0; continue; }
  pc = 0x472692; continue;
 }
 0x472692 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edi)), 0x5du8); }
  if !cpu.zf { pc = 0x4726a0; continue; }
  pc = 0x472697; continue;
 }
 0x472697 => {
  { let v: u8 = 0x5du8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u8 = 0x20u8; cpu.w8(0xffffffa7u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4726a3; continue;
 }
 0x4726a0 => {
  { let v: u8 = cpu.r8(0xffffffcbu32.wrapping_add(cpu.ebp)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  pc = 0x4726a3; continue;
 }
 0x4726a3 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0x5du8); }
  if cpu.zf { pc = 0x472708; continue; }
  pc = 0x4726a9; continue;
 }
 0x4726a9 => {
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub8((cpu.eax as u8), 0x2du8); }
  if !cpu.zf { pc = 0x4726ef; continue; }
  pc = 0x4726ae; continue;
 }
 0x4726ae => {
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x4726ef; continue; }
  pc = 0x4726b2; continue;
 }
 0x4726b2 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), 0x5du8); }
  if cpu.zf { pc = 0x4726ef; continue; }
  pc = 0x4726b9; continue;
 }
 0x4726b9 => {
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub8((cpu.edx as u8), (cpu.ecx as u8)); }
  if !cpu.cf { pc = 0x4726c2; continue; }
  pc = 0x4726be; continue;
 }
 0x4726be => {
  { let v: u8 = (cpu.ecx as u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x4726c6; continue;
 }
 0x4726c2 => {
  { let v: u8 = (cpu.edx as u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  pc = 0x4726c6; continue;
 }
 0x4726c6 => {
  { cpu.sub8((cpu.edx as u8), (cpu.eax as u8)); }
  if (!cpu.cf && !cpu.zf) { pc = 0x4726eb; continue; }
  pc = 0x4726ca; continue;
 }
 0x4726ca => {
  { let v: u32 = (cpu.edx as u8) as u32; cpu.edx = v; }
  { let v: u32 = (cpu.eax as u8) as u32; cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.edx); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x4726d3; continue;
 }
 0x4726d3 => {
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.ecx & 0x7u32; cpu.ecx = v; }
  { let v: u8 = 0x1u8; cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.shr32(cpu.eax, 3u32); cpu.eax = v; }
  { let v: u8 = cpu.shl8((cpu.ebx as u8), (cpu.ecx & 0xff)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = 0xffffff9cu32.wrapping_add(cpu.ebp).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  if !cpu.zf { pc = 0x4726d3; continue; }
  pc = 0x4726eb; continue;
 }
 0x4726eb => {
  { let v: u8 = (cpu.edx as u8) ^ (cpu.edx as u8); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  pc = 0x4726a3; continue;
 }
 0x4726ef => {
  { let v: u32 = (cpu.eax as u8) as u32; cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.ecx & 0x7u32; cpu.ecx = v; }
  { let v: u8 = 0x1u8; cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.shr32(cpu.eax, 3u32); cpu.eax = v; }
  { let v: u8 = cpu.shl8((cpu.ebx as u8), (cpu.ecx & 0xff)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = 0xffffff9cu32.wrapping_add(cpu.ebp).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x4726a3; continue;
 }
 0x472708 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edi)), 0x0u8); }
  if cpu.zf { pc = 0x472b12; continue; }
  pc = 0x472711; continue;
 }
 0x472711 => {
  { cpu.sub32(cpu.r32(0xffffffc4u32.wrapping_add(cpu.ebp)), 0x7bu32); }
  if !cpu.zf { pc = 0x47271a; continue; }
  pc = 0x472717; continue;
 }
 0x472717 => {
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x47271a; continue;
 }
 0x47271a => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffd0u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x47272f); f_00472b82(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x472731; continue;
 }
 0x472731 => {
  { cpu.sub32(cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x472745; continue; }
  pc = 0x472737; continue;
 }
 0x472737 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4727e1; continue; }
  pc = 0x472745; continue;
 }
 0x472745 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x47274e); f_00472b68(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x4727d5; continue; }
  pc = 0x472757; continue;
 }
 0x472757 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ecx & 0x7u32; cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  { let v: u32 = cpu.r8(0xffffffe8u32.wrapping_add(cpu.ebp)) as i8 as i32 as u32; cpu.ebx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, (cpu.ecx & 0xff)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 3u32); cpu.ecx = v; }
  { let v: u32 = cpu.r8(0xffffff9cu32.wrapping_add(cpu.ebp).wrapping_add(cpu.ecx.wrapping_mul(1))) as i8 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ebx; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.edx); }
  if cpu.zf { pc = 0x4727d5; continue; }
  pc = 0x472775; continue;
 }
 0x472775 => {
  { cpu.sub8(cpu.r8(0xfffffff2u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x4727cd; continue; }
  pc = 0x47277b; continue;
 }
 0x47277b => {
  { cpu.sub8(cpu.r8(0xffffffeau32.wrapping_add(cpu.ebp)), 0x0u8); }
  if cpu.zf { pc = 0x4727c2; continue; }
  pc = 0x472781; continue;
 }
 0x472781 => {
  { let v: u32 = cpu.r32(0x4828c0u32); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xffffffc8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = (cpu.eax as u8) as u32; cpu.eax = v; }
  { cpu.and8(cpu.r8(0x1u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))), 0x80u8); }
  if cpu.zf { pc = 0x4727a1; continue; }
  pc = 0x472794; continue;
 }
 0x472794 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x47279d); f_00472b68(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xffffffc9u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4727a1; continue;
 }
 0x4727a1 => {
  { let v = cpu.r32(0x482accu32); cpu.push(v); }
  { let v: u32 = 0xffffffc8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffc2u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4727b4); f_00475977(cpu);
  { let v: u16 = cpu.r16(0xffffffc2u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x4727c5; continue;
 }
 0x4727c2 => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x4727c5; continue;
 }
 0x4727c5 => {
  { let v: u32 = cpu.esi; cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x472731; continue;
 }
 0x4727cd => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffd0u32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffd0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x472731; continue;
 }
 0x4727d5 => {
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4727df); f_00472b82(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4727e1; continue;
 }
 0x4727e1 => {
  { cpu.sub32(cpu.r32(0xffffffd0u32.wrapping_add(cpu.ebp)), cpu.esi); }
  if cpu.zf { pc = 0x472b12; continue; }
  pc = 0x4727ea; continue;
 }
 0x4727ea => {
  { cpu.sub8(cpu.r8(0xfffffff2u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x472a73; continue; }
  pc = 0x4727f4; continue;
 }
 0x4727f4 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffccu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0xffffffc4u32.wrapping_add(cpu.ebp)), 0x63u32); }
  if cpu.zf { pc = 0x472a73; continue; }
  pc = 0x472801; continue;
 }
 0x472801 => {
  { cpu.sub8(cpu.r8(0xffffffeau32.wrapping_add(cpu.ebp)), 0x0u8); }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  if cpu.zf { pc = 0x472813; continue; }
  pc = 0x47280a; continue;
 }
 0x47280a => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.eax)) & 0x0u16; cpu.w16(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x472a73; continue;
 }
 0x472813 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) & 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x472a73; continue;
 }
 0x47281b => {
  { let v: u8 = 0x1u8; cpu.w8(0xfffffff3u32.wrapping_add(cpu.ebp), v); }
  pc = 0x47281f; continue;
 }
 0x47281f => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0x2du32); }
  if !cpu.zf { pc = 0x47282d; continue; }
  pc = 0x472827; continue;
 }
 0x472827 => {
  { let v: u8 = 0x1u8; cpu.w8(0xffffffe9u32.wrapping_add(cpu.ebp), v); }
  pc = 0x472832; continue;
 }
 0x47282d => {
  { cpu.sub32(cpu.ebx, 0x2bu32); }
  if !cpu.zf { pc = 0x472854; continue; }
  pc = 0x472832; continue;
 }
 0x472832 => {
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x472843; continue; }
  pc = 0x472837; continue;
 }
 0x472837 => {
  { cpu.sub32(cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x472843; continue; }
  pc = 0x47283d; continue;
 }
 0x47283d => {
  { let v: u8 = 0x1u8; cpu.w8(0xfffffff1u32.wrapping_add(cpu.ebp), v); }
  pc = 0x472854; continue;
 }
 0x472843 => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x47284e); f_00472b68(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x472851; continue;
 }
 0x472851 => {
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x472854; continue;
 }
 0x472854 => {
  { cpu.sub32(cpu.r32(0xffffffd0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x47296d; continue; }
  pc = 0x47285e; continue;
 }
 0x47285e => {
  { cpu.sub8(cpu.r8(0xfffffff1u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x47294b; continue; }
  pc = 0x472868; continue;
 }
 0x472868 => {
  { cpu.sub32(cpu.esi, 0x78u32); }
  if !cpu.zf { pc = 0x4728bc; continue; }
  pc = 0x47286d; continue;
 }
 0x47286d => {
  { cpu.sub32(cpu.r32(0x482accu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x472885; continue; }
  pc = 0x472876; continue;
 }
 0x472876 => {
  { let v = 0x80u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x472881); f_0046f424(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x472892; continue;
 }
 0x472885 => {
  { let v: u32 = cpu.r32(0x4828c0u32); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x80u32; cpu.eax = v; }
  pc = 0x472892; continue;
 }
 0x472892 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x47293d; continue; }
  pc = 0x47289a; continue;
 }
 0x47289a => {
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = 0x4u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.push(0x4728a8); f_00475aa0(cpu);
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x4728b4); f_00472b31(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x47290f; continue;
 }
 0x4728bc => {
  { cpu.sub32(cpu.r32(0x482accu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4728d1; continue; }
  pc = 0x4728c5; continue;
 }
 0x4728c5 => {
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4728cd); f_0046f424(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4728dc; continue;
 }
 0x4728d1 => {
  { let v: u32 = cpu.r32(0x4828c0u32); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x4u32; cpu.eax = v; }
  pc = 0x4728dc; continue;
 }
 0x4728dc => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x47293d; continue; }
  pc = 0x4728e0; continue;
 }
 0x4728e0 => {
  { cpu.sub32(cpu.esi, 0x6fu32); }
  if !cpu.zf { pc = 0x4728fa; continue; }
  pc = 0x4728e5; continue;
 }
 0x4728e5 => {
  { cpu.sub32(cpu.ebx, 0x38u32); }
  if (cpu.sf == cpu.of) { pc = 0x47293d; continue; }
  pc = 0x4728ea; continue;
 }
 0x4728ea => {
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = 0x3u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.push(0x4728f8); f_00475aa0(cpu);
  pc = 0x472909; continue;
 }
 0x4728fa => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xau32; cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x472909); f_00473860(cpu);
  pc = 0x472909; continue;
 }
 0x472909 => {
  { let v: u32 = cpu.eax; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x47290f; continue;
 }
 0x47290f => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xffffffd0u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v: u32 = cpu.add32(cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)), cpu.eax); cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.adc32(cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)), cpu.edx); cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x472927; continue; }
  pc = 0x472922; continue;
 }
 0x472922 => {
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x47294b; continue; }
  pc = 0x472927; continue;
 }
 0x472927 => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x472932); f_00472b68(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x472868; continue;
 }
 0x47293d => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x472949); f_00472b82(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x47294b; continue;
 }
 0x47294b => {
  { cpu.sub8(cpu.r8(0xffffffe9u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if cpu.zf { pc = 0x472a31; continue; }
  pc = 0x472955; continue;
 }
 0x472955 => {
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.adc32(cpu.ecx, 0x0u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.neg32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x472a31; continue;
 }
 0x47296d => {
  { cpu.sub8(cpu.r8(0xfffffff1u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x472a29; continue; }
  pc = 0x472977; continue;
 }
 0x472977 => {
  { cpu.sub32(cpu.esi, 0x78u32); }
  if cpu.zf { pc = 0x4729bb; continue; }
  pc = 0x47297c; continue;
 }
 0x47297c => {
  { cpu.sub32(cpu.esi, 0x70u32); }
  if cpu.zf { pc = 0x4729bb; continue; }
  pc = 0x472981; continue;
 }
 0x472981 => {
  { cpu.sub32(cpu.r32(0x482accu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x472996; continue; }
  pc = 0x47298a; continue;
 }
 0x47298a => {
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x472992); f_0046f424(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4729a1; continue;
 }
 0x472996 => {
  { let v: u32 = cpu.r32(0x4828c0u32); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x4u32; cpu.eax = v; }
  pc = 0x4729a1; continue;
 }
 0x4729a1 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x472a1b; continue; }
  pc = 0x4729a5; continue;
 }
 0x4729a5 => {
  { cpu.sub32(cpu.esi, 0x6fu32); }
  if !cpu.zf { pc = 0x4729b4; continue; }
  pc = 0x4729aa; continue;
 }
 0x4729aa => {
  { cpu.sub32(cpu.ebx, 0x38u32); }
  if (cpu.sf == cpu.of) { pc = 0x472a1b; continue; }
  pc = 0x4729af; continue;
 }
 0x4729af => {
  { let v: u32 = cpu.shl32(cpu.edi, 3u32); cpu.edi = v; }
  pc = 0x4729f3; continue;
 }
 0x4729b4 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edi.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = cpu.shl32(cpu.edi, 1u32); cpu.edi = v; }
  pc = 0x4729f3; continue;
 }
 0x4729bb => {
  { cpu.sub32(cpu.r32(0x482accu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4729d3; continue; }
  pc = 0x4729c4; continue;
 }
 0x4729c4 => {
  { let v = 0x80u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4729cf); f_0046f424(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4729e0; continue;
 }
 0x4729d3 => {
  { let v: u32 = cpu.r32(0x4828c0u32); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x80u32; cpu.eax = v; }
  pc = 0x4729e0; continue;
 }
 0x4729e0 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x472a1b; continue; }
  pc = 0x4729e4; continue;
 }
 0x4729e4 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.shl32(cpu.edi, 4u32); cpu.edi = v; }
  cpu.push(0x4729ed); f_00472b31(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4729f3; continue;
 }
 0x4729f3 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  { let v: u32 = 0xffffffd0u32.wrapping_add(cpu.edi).wrapping_add(cpu.ebx.wrapping_mul(1)); cpu.edi = v; }
  if cpu.zf { pc = 0x472a05; continue; }
  pc = 0x472a00; continue;
 }
 0x472a00 => {
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x472a29; continue; }
  pc = 0x472a05; continue;
 }
 0x472a05 => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x472a10); f_00472b68(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x472977; continue;
 }
 0x472a1b => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x472a27); f_00472b82(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x472a29; continue;
 }
 0x472a29 => {
  { cpu.sub8(cpu.r8(0xffffffe9u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if cpu.zf { pc = 0x472a31; continue; }
  pc = 0x472a2f; continue;
 }
 0x472a2f => {
  { let v: u32 = cpu.neg32(cpu.edi); cpu.edi = v; }
  pc = 0x472a31; continue;
 }
 0x472a31 => {
  { cpu.sub32(cpu.esi, 0x46u32); }
  if !cpu.zf { pc = 0x472a3a; continue; }
  pc = 0x472a36; continue;
 }
 0x472a36 => {
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x472a3a; continue;
 }
 0x472a3a => {
  { cpu.sub32(cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x472b12; continue; }
  pc = 0x472a44; continue;
 }
 0x472a44 => {
  { cpu.sub8(cpu.r8(0xfffffff2u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x472a73; continue; }
  pc = 0x472a4a; continue;
 }
 0x472a4a => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffccu32.wrapping_add(cpu.ebp), v); }
  pc = 0x472a4d; continue;
 }
 0x472a4d => {
  { cpu.sub32(cpu.r32(0xffffffd0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x472a63; continue; }
  pc = 0x472a53; continue;
 }
 0x472a53 => {
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  pc = 0x472a73; continue;
 }
 0x472a63 => {
  { cpu.sub8(cpu.r8(0xfffffff3u32.wrapping_add(cpu.ebp)), 0x0u8); }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  if cpu.zf { pc = 0x472a70; continue; }
  pc = 0x472a6c; continue;
 }
 0x472a6c => {
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x472a73; continue;
 }
 0x472a70 => {
  { let v: u16 = (cpu.edi as u16); cpu.w16(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x472a73; continue;
 }
 0x472a73 => {
  { let v: u8 = cpu.inc8(cpu.r8(0xffffffebu32.wrapping_add(cpu.ebp))); cpu.w8(0xffffffebu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  pc = 0x472ac0; continue;
 }
 0x472a7e => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x472a87); f_00472b68(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) as u32; cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x472aed; continue; }
  pc = 0x472a98; continue;
 }
 0x472a98 => {
  { let v: u32 = cpu.r32(0x4828c0u32); cpu.ecx = v; }
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { cpu.and8(cpu.r8(0x1u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))), 0x80u8); }
  if cpu.zf { pc = 0x472ac0; continue; }
  pc = 0x472aa8; continue;
 }
 0x472aa8 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x472ab1); f_00472b68(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) as u32; cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x472afb; continue; }
  pc = 0x472abd; continue;
 }
 0x472abd => {
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x472ac0; continue;
 }
 0x472ac0 => {
  { cpu.sub32(cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x472ad6; continue; }
  pc = 0x472ac6; continue;
 }
 0x472ac6 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.esi)), 0x25u8); }
  if !cpu.zf { pc = 0x472b18; continue; }
  pc = 0x472acb; continue;
 }
 0x472acb => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x1u32.wrapping_add(cpu.eax)), 0x6eu8); }
  if !cpu.zf { pc = 0x472b18; continue; }
  pc = 0x472ad4; continue;
 }
 0x472ad4 => {
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x472ad6; continue;
 }
 0x472ad6 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if !cpu.zf { pc = 0x472136; continue; }
  pc = 0x472ae0; continue;
 }
 0x472ae0 => {
  pc = 0x472b12; continue;
 }
 0x472ae2 => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  pc = 0x472af2; continue;
 }
 0x472aed => {
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  pc = 0x472af2; continue;
 }
 0x472af2 => {
  cpu.push(0x472af7); f_00472b82(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x472b12; continue;
 }
 0x472afb => {
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x472b05); f_00472b82(cpu);
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x472b0f); f_00472b82(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x472b12; continue;
 }
 0x472b12 => {
  { cpu.sub32(cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x472b29; continue; }
  pc = 0x472b18; continue;
 }
 0x472b18 => {
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x472b2c; continue; }
  pc = 0x472b1f; continue;
 }
 0x472b1f => {
  { cpu.sub8(cpu.r8(0xffffffebu32.wrapping_add(cpu.ebp)), (cpu.eax as u8)); }
  if !cpu.zf { pc = 0x472b2c; continue; }
  pc = 0x472b24; continue;
 }
 0x472b24 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x472b2c; continue;
 }
 0x472b29 => {
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x472b2c; continue;
 }
 0x472b2c => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00472b31(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x472b31); }
 let mut pc: u32 = 0x472b31;
 loop { match pc {
 0x472b31 => {
  { cpu.sub32(cpu.r32(0x482accu32), 0x1u32); }
  { let v = cpu.esi; cpu.push(v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x472b4b; continue; }
  pc = 0x472b3b; continue;
 }
 0x472b3b => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x472b47); f_0046f424(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x472b5a; continue;
 }
 0x472b4b => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x4828c0u32); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x4u32; cpu.eax = v; }
  pc = 0x472b5a; continue;
 }
 0x472b5a => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x472b64; continue; }
  pc = 0x472b5e; continue;
 }
 0x472b5e => {
  { let v: u32 = cpu.esi & 0xffffffdfu32; cpu.esi = v; }
  { let v: u32 = cpu.sub32(cpu.esi, 0x7u32); cpu.esi = v; }
  pc = 0x472b64; continue;
 }
 0x472b64 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00472b68(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x472b68); }
 let mut pc: u32 = 0x472b68;
 loop { match pc {
 0x472b68 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0x4u32.wrapping_add(cpu.edx))); cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  if cpu.sf { pc = 0x472b7a; continue; }
  pc = 0x472b71; continue;
 }
 0x472b71 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)) as u32; cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x472b7a => {
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x472b80); f_0046f4c4(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00472b82(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x472b82); }
 let mut pc: u32 = 0x472b82;
 loop { match pc {
 0x472b82 => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.esp)), 0xffffffffu32); }
  if cpu.zf { pc = 0x472b98; continue; }
  pc = 0x472b89; continue;
 }
 0x472b89 => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x472b96); f_00475abf(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x472b98; continue;
 }
 0x472b98 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00472b99(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x472b99); }
 let mut pc: u32 = 0x472b99;
 loop { match pc {
 0x472b99 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  pc = 0x472b9f; continue;
 }
 0x472b9f => {
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.esi))); cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x472baa); f_00472b68(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x472bb2); f_0046ccdc(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x472b9f; continue; }
  pc = 0x472bb8; continue;
 }
 0x472bb8 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00472bbd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x472bbd); }
 let mut pc: u32 = 0x472bbd;
 loop { match pc {
 0x472bbd => {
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
pub fn f_00472bcf(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x472bcf); }
 let mut pc: u32 = 0x472bcf;
 loop { match pc {
 0x472bcf => {
  { let v: u32 = cpu.r32(0x48a710u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x472be7; continue; }
  pc = 0x472bd8; continue;
 }
 0x472bd8 => {
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.push(v); }
  let t = cpu.eax; cpu.push(0x472bde); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x472be7; continue; }
  pc = 0x472be3; continue;
 }
 0x472be3 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x472be7 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00472bea(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x472bea); }
 let mut pc: u32 = 0x472bea;
 loop { match pc {
 0x472bea => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esp)), cpu.eax); }
  { let v = 0x1000u32; cpu.push(v); }
  { let v: u8 = (cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x479198u32); cpu.push(0x472c01); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.eax; cpu.w32(0x48ae00u32, v); }
  if cpu.zf { pc = 0x472c1f; continue; }
  pc = 0x472c0a; continue;
 }
 0x472c0a => {
  cpu.push(0x472c0f); f_00472c26(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x472c22; continue; }
  pc = 0x472c13; continue;
 }
 0x472c13 => {
  { let v = cpu.r32(0x48ae00u32); cpu.push(v); }
  let t = cpu.r32(0x479194u32); cpu.push(0x472c1f); cpu.call(t);
  pc = 0x472c1f; continue;
 }
 0x472c1f => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x472c22 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00472c26(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x472c26); }
 let mut pc: u32 = 0x472c26;
 loop { match pc {
 0x472c26 => {
  { let v = 0x140u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x48ae00u32); cpu.push(v); }
  let t = cpu.r32(0x479150u32); cpu.push(0x472c39); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.eax; cpu.w32(0x48adfcu32, v); }
  if !cpu.zf { pc = 0x472c43; continue; }
  pc = 0x472c42; continue;
 }
 0x472c42 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x472c43 => {
  { let v: u32 = cpu.r32(0x48adf4u32) & 0x0u32; cpu.w32(0x48adf4u32, v); }
  { let v: u32 = cpu.and32(cpu.r32(0x48adf8u32), 0x0u32); cpu.w32(0x48adf8u32, v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x48adf0u32, v); }
  { let v: u32 = 0x10u32; cpu.w32(0x48ade8u32, v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00472c64(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x472c64); }
 let mut pc: u32 = 0x472c64;
 loop { match pc {
 0x472c64 => {
  { let v: u32 = cpu.r32(0x48adf8u32); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x48adfcu32); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.ecx = v; }
  pc = 0x472c74; continue;
 }
 0x472c74 => {
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.cf { pc = 0x472c8c; continue; }
  pc = 0x472c78; continue;
 }
 0x472c78 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.r32(0xcu32.wrapping_add(cpu.eax))); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0x100000u32); }
  if cpu.cf { pc = 0x472c8e; continue; }
  pc = 0x472c87; continue;
 }
 0x472c87 => {
  { let v: u32 = cpu.eax.wrapping_add(0x14u32); cpu.eax = v; }
  pc = 0x472c74; continue;
 }
 0x472c8c => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x472c8e; continue;
 }
 0x472c8e => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00472c8f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x472c8f); }
 let mut pc: u32 = 0x472c8f;
 loop { match pc {
 0x472c8f => {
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
  if !cpu.zf { pc = 0x472d55; continue; }
  pc = 0x472cd6; continue;
 }
 0x472cd6 => {
  { let v: u32 = cpu.sar32(cpu.ecx, 4u32); cpu.ecx = v; }
  { let v = 0x3fu32; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.ecx, cpu.edi); }
  if (cpu.cf || cpu.zf) { pc = 0x472ce7; continue; }
  pc = 0x472ce4; continue;
 }
 0x472ce4 => {
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x472ce7; continue;
 }
 0x472ce7 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(1))); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x8u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(1)))); }
  if !cpu.zf { pc = 0x472d39; continue; }
  pc = 0x472cf1; continue;
 }
 0x472cf1 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x20u32); }
  if !cpu.cf { pc = 0x472d15; continue; }
  pc = 0x472cf9; continue;
 }
 0x472cf9 => {
  { let v: u32 = 0x80000000u32; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.edi, (cpu.ecx & 0xff)); cpu.edi = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = !cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))) & cpu.edi; cpu.w32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4)), v); }
  { let v: u8 = cpu.dec8(cpu.r8(0x0u32.wrapping_add(cpu.ecx))); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  if !cpu.zf { pc = 0x472d39; continue; }
  pc = 0x472d0e; continue;
 }
 0x472d0e => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) & cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x472d39; continue;
 }
 0x472d15 => {
  { let v: u32 = cpu.ecx.wrapping_add(0xffffffe0u32); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.edi, (cpu.ecx & 0xff)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = !cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.r32(0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))) & cpu.edi; cpu.w32(0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4)), v); }
  { let v: u8 = cpu.dec8(cpu.r8(0x0u32.wrapping_add(cpu.ecx))); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  if !cpu.zf { pc = 0x472d39; continue; }
  pc = 0x472d33; continue;
 }
 0x472d33 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)) & cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  pc = 0x472d39; continue;
 }
 0x472d39 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(1))); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(1))); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(1))); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(1))); cpu.edi = v; }
  { let v: u32 = cpu.ebx.wrapping_add(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.ebx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x472d55; continue;
 }
 0x472d55 => {
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v: u32 = cpu.sar32(cpu.edi, 4u32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.edi, 0x3fu32); }
  if (cpu.cf || cpu.zf) { pc = 0x472d63; continue; }
  pc = 0x472d60; continue;
 }
 0x472d60 => {
  { let v = 0x3fu32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x472d63; continue;
 }
 0x472d63 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x1u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x472e12; continue; }
  pc = 0x472d72; continue;
 }
 0x472d72 => {
  { let v: u32 = cpu.edx.wrapping_sub(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 4u32); cpu.ecx = v; }
  { let v = 0x3fu32; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  { cpu.sub32(cpu.ecx, cpu.edx); }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  if (cpu.cf || cpu.zf) { pc = 0x472d8e; continue; }
  pc = 0x472d89; continue;
 }
 0x472d89 => {
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  pc = 0x472d8e; continue;
 }
 0x472d8e => {
  { let v: u32 = cpu.ebx.wrapping_add(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.sar32(cpu.edi, 4u32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.edx); }
  if (cpu.cf || cpu.zf) { pc = 0x472da0; continue; }
  pc = 0x472d9e; continue;
 }
 0x472d9e => {
  { let v: u32 = cpu.edx; cpu.edi = v; }
  pc = 0x472da0; continue;
 }
 0x472da0 => {
  { cpu.sub32(cpu.ecx, cpu.edi); }
  if cpu.zf { pc = 0x472e0f; continue; }
  pc = 0x472da4; continue;
 }
 0x472da4 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.r32(0x8u32.wrapping_add(cpu.ecx))); }
  if !cpu.zf { pc = 0x472df7; continue; }
  pc = 0x472daf; continue;
 }
 0x472daf => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x20u32); }
  if !cpu.cf { pc = 0x472dd3; continue; }
  pc = 0x472db7; continue;
 }
 0x472db7 => {
  { let v: u32 = 0x80000000u32; cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.edx, (cpu.ecx & 0xff)); cpu.edx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = !cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))) & cpu.edx; cpu.w32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4)), v); }
  { let v: u8 = cpu.dec8(cpu.r8(0x0u32.wrapping_add(cpu.ecx))); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  if !cpu.zf { pc = 0x472df7; continue; }
  pc = 0x472dcc; continue;
 }
 0x472dcc => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) & cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x472df7; continue;
 }
 0x472dd3 => {
  { let v: u32 = cpu.ecx.wrapping_add(0xffffffe0u32); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.edx, (cpu.ecx & 0xff)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = !cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.r32(0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))) & cpu.edx; cpu.w32(0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4)), v); }
  { let v: u8 = cpu.dec8(cpu.r8(0x0u32.wrapping_add(cpu.ecx))); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  if !cpu.zf { pc = 0x472df7; continue; }
  pc = 0x472df1; continue;
 }
 0x472df1 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)) & cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  pc = 0x472df7; continue;
 }
 0x472df7 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  pc = 0x472e0f; continue;
 }
 0x472e0f => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  pc = 0x472e12; continue;
 }
 0x472e12 => {
  { cpu.sub32(cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x472e21; continue; }
  pc = 0x472e18; continue;
 }
 0x472e18 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), cpu.edi); }
  if cpu.zf { pc = 0x472eaa; continue; }
  pc = 0x472e21; continue;
 }
 0x472e21 => {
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
  if !cpu.zf { pc = 0x472eaa; continue; }
  pc = 0x472e47; continue;
 }
 0x472e47 => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub32(cpu.edi, 0x20u32); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xfu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.inc8((cpu.ecx as u8)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x4u32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  if !cpu.cf { pc = 0x472e7e; continue; }
  pc = 0x472e59; continue;
 }
 0x472e59 => {
  { cpu.sub8(cpu.r8(0xfu32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x472e6d; continue; }
  pc = 0x472e5f; continue;
 }
 0x472e5f => {
  { let v: u32 = 0x80000000u32; cpu.ebx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.ebx, (cpu.ecx & 0xff)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x472e6d; continue;
 }
 0x472e6d => {
  { let v: u32 = 0x80000000u32; cpu.ebx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.ebx, (cpu.ecx & 0xff)); cpu.ebx = v; }
  { let v: u32 = 0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), cpu.ebx); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x472ea7; continue;
 }
 0x472e7e => {
  { cpu.sub8(cpu.r8(0xfu32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x472e94; continue; }
  pc = 0x472e84; continue;
 }
 0x472e84 => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.ebx = v; }
  { let v: u32 = cpu.shr32(cpu.ebx, (cpu.ecx & 0xff)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)) | cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  pc = 0x472e94; continue;
 }
 0x472e94 => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.edi, (cpu.ecx & 0xff)); cpu.edi = v; }
  { let v: u32 = 0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), cpu.edi); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x472ea7; continue;
 }
 0x472ea7 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  pc = 0x472eaa; continue;
 }
 0x472eaa => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(1)), v); }
  { let v: u32 = cpu.dec32(cpu.r32(0x0u32.wrapping_add(cpu.eax))); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if !cpu.zf { pc = 0x472fb5; continue; }
  pc = 0x472ebb; continue;
 }
 0x472ebb => {
  { let v: u32 = cpu.r32(0x48adf4u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x472fa7; continue; }
  pc = 0x472ec8; continue;
 }
 0x472ec8 => {
  { let v: u32 = cpu.r32(0x48adecu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x47919cu32); cpu.edi = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 15u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.r32(0xcu32.wrapping_add(cpu.eax))); cpu.ecx = v; }
  { let v: u32 = 0x8000u32; cpu.ebx = v; }
  { let v = 0x4000u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x472ee8); cpu.call(t);
  { let v: u32 = cpu.r32(0x48adecu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x48adf4u32); cpu.eax = v; }
  { let v: u32 = 0x80000000u32; cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.edx, (cpu.ecx & 0xff)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)) | cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x48adf4u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x48adecu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4))) & 0x0u32; cpu.w32(0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0x48adf4u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u8 = cpu.dec8(cpu.r8(0x43u32.wrapping_add(cpu.eax))); cpu.w8(0x43u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x48adf4u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.sub8(cpu.r8(0x43u32.wrapping_add(cpu.ecx)), 0x0u8); }
  if !cpu.zf { pc = 0x472f35; continue; }
  pc = 0x472f2c; continue;
 }
 0x472f2c => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)) & 0xfffffffeu32; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x48adf4u32); cpu.eax = v; }
  pc = 0x472f35; continue;
 }
 0x472f35 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.eax)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x472fa7; continue; }
  pc = 0x472f3b; continue;
 }
 0x472f3b => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.push(v); }
  let t = cpu.edi; cpu.push(0x472f43); cpu.call(t);
  { let v: u32 = cpu.r32(0x48adf4u32); cpu.eax = v; }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x48ae00u32); cpu.push(v); }
  let t = cpu.r32(0x47914cu32); cpu.push(0x472f59); cpu.call(t);
  { let v: u32 = cpu.r32(0x48adf8u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x48adfcu32); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x48adf4u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.eax); cpu.ecx = v; }
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(1)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x472f82); f_0046b170(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0x48adf8u32)); cpu.w32(0x48adf8u32, v); }
  { cpu.sub32(cpu.eax, cpu.r32(0x48adf4u32)); }
  if (cpu.cf || cpu.zf) { pc = 0x472f99; continue; }
  pc = 0x472f96; continue;
 }
 0x472f96 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x14u32); cpu.eax = v; }
  pc = 0x472f99; continue;
 }
 0x472f99 => {
  { let v: u32 = cpu.r32(0x48adfcu32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x48adf0u32, v); }
  pc = 0x472faa; continue;
 }
 0x472fa7 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x472faa; continue;
 }
 0x472faa => {
  { let v: u32 = cpu.eax; cpu.w32(0x48adf4u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0x48adecu32, v); }
  pc = 0x472fb5; continue;
 }
 0x472fb5 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00472fba(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x472fba); }
 let mut pc: u32 = 0x472fba;
 loop { match pc {
 0x472fba => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x48adf8u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x48adfcu32); cpu.edx = v; }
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
  if (cpu.sf == cpu.of) { pc = 0x472ffa; continue; }
  pc = 0x472fec; continue;
 }
 0x472fec => {
  { let v: u32 = cpu.esi | 0xffffffffu32; cpu.esi = v; }
  { let v: u32 = cpu.shr32(cpu.esi, (cpu.ecx & 0xff)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x47300a; continue;
 }
 0x472ffa => {
  { let v: u32 = cpu.ecx.wrapping_add(0xffffffe0u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax | 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.shr32(cpu.eax, (cpu.ecx & 0xff)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x47300a; continue;
 }
 0x47300a => {
  { let v: u32 = cpu.r32(0x48adf0u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.edi); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  if !cpu.cf { pc = 0x473031; continue; }
  pc = 0x473018; continue;
 }
 0x473018 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.ecx & cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.edi & cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.or32(cpu.ecx, cpu.edi); cpu.ecx = v; }
  if !cpu.zf { pc = 0x473031; continue; }
  pc = 0x473026; continue;
 }
 0x473026 => {
  { let v: u32 = cpu.ebx.wrapping_add(0x14u32); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  if cpu.cf { pc = 0x473018; continue; }
  pc = 0x473031; continue;
 }
 0x473031 => {
  { cpu.sub32(cpu.ebx, cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); }
  if !cpu.zf { pc = 0x4730af; continue; }
  pc = 0x473036; continue;
 }
 0x473036 => {
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  pc = 0x473038; continue;
 }
 0x473038 => {
  { cpu.sub32(cpu.ebx, cpu.eax); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  if !cpu.cf { pc = 0x473054; continue; }
  pc = 0x47303f; continue;
 }
 0x47303f => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.ecx & cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.edi & cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.or32(cpu.ecx, cpu.edi); cpu.ecx = v; }
  if !cpu.zf { pc = 0x473052; continue; }
  pc = 0x47304d; continue;
 }
 0x47304d => {
  { let v: u32 = cpu.ebx.wrapping_add(0x14u32); cpu.ebx = v; }
  pc = 0x473038; continue;
 }
 0x473052 => {
  { cpu.sub32(cpu.ebx, cpu.eax); }
  pc = 0x473054; continue;
 }
 0x473054 => {
  if !cpu.zf { pc = 0x4730af; continue; }
  pc = 0x473056; continue;
 }
 0x473056 => {
  { cpu.sub32(cpu.ebx, cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); }
  if !cpu.cf { pc = 0x47306c; continue; }
  pc = 0x47305b; continue;
 }
 0x47305b => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebx)), 0x0u32); }
  if !cpu.zf { pc = 0x473069; continue; }
  pc = 0x473061; continue;
 }
 0x473061 => {
  { let v: u32 = cpu.ebx.wrapping_add(0x14u32); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x473056; continue;
 }
 0x473069 => {
  { cpu.sub32(cpu.ebx, cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); }
  pc = 0x47306c; continue;
 }
 0x47306c => {
  if !cpu.zf { pc = 0x473094; continue; }
  pc = 0x47306e; continue;
 }
 0x47306e => {
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  pc = 0x473070; continue;
 }
 0x473070 => {
  { cpu.sub32(cpu.ebx, cpu.eax); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  if !cpu.cf { pc = 0x473084; continue; }
  pc = 0x473077; continue;
 }
 0x473077 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebx)), 0x0u32); }
  if !cpu.zf { pc = 0x473082; continue; }
  pc = 0x47307d; continue;
 }
 0x47307d => {
  { let v: u32 = cpu.ebx.wrapping_add(0x14u32); cpu.ebx = v; }
  pc = 0x473070; continue;
 }
 0x473082 => {
  { cpu.sub32(cpu.ebx, cpu.eax); }
  pc = 0x473084; continue;
 }
 0x473084 => {
  if !cpu.zf { pc = 0x473094; continue; }
  pc = 0x473086; continue;
 }
 0x473086 => {
  cpu.push(0x47308b); f_004732c3(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x4730a8; continue; }
  pc = 0x473094; continue;
 }
 0x473094 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x47309a); f_00473374(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x4730af; continue; }
  pc = 0x4730a8; continue;
 }
 0x4730a8 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x4732be; continue;
 }
 0x4730af => {
  { let v: u32 = cpu.ebx; cpu.w32(0x48adf0u32, v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0xffffffffu32); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x4730d6; continue; }
  pc = 0x4730c2; continue;
 }
 0x4730c2 => {
  { let v: u32 = cpu.r32(0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4))); cpu.edi = v; }
  { let v: u32 = cpu.ecx & cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.edi & cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.or32(cpu.ecx, cpu.edi); cpu.ecx = v; }
  if !cpu.zf { pc = 0x47310d; continue; }
  pc = 0x4730d6; continue;
 }
 0x4730d6 => {
  { let v: u32 = cpu.r32(0xc4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.edx & cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.esi & cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x44u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.or32(cpu.edx, cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  if !cpu.zf { pc = 0x47310a; continue; }
  pc = 0x4730f3; continue;
 }
 0x4730f3 => {
  { let v: u32 = cpu.r32(0x84u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx & cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.edi & cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edi = v; }
  { let v: u32 = cpu.or32(cpu.edx, cpu.edi); cpu.edx = v; }
  if cpu.zf { pc = 0x4730f3; continue; }
  pc = 0x47310a; continue;
 }
 0x47310a => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  pc = 0x47310d; continue;
 }
 0x47310d => {
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.imul2_32(cpu.ecx, 0x204u32); cpu.ecx = v; }
  { let v: u32 = 0x144u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, cpu.esi); cpu.ecx = v; }
  if !cpu.zf { pc = 0x473136; continue; }
  pc = 0x473129; continue;
 }
 0x473129 => {
  { let v: u32 = cpu.r32(0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4))); cpu.ecx = v; }
  { let v = 0x20u32; cpu.push(v); }
  { let v: u32 = cpu.ecx & cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x473136; continue;
 }
 0x473136 => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x47313f; continue; }
  pc = 0x47313a; continue;
 }
 0x47313a => {
  { let v: u32 = cpu.shl32(cpu.ecx, 1u32); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x473136; continue;
 }
 0x47313f => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edi.wrapping_mul(8))); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp))); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.sar32(cpu.esi, 4u32); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x3fu32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x47315c; continue; }
  pc = 0x473159; continue;
 }
 0x473159 => {
  { let v = 0x3fu32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x47315c; continue;
 }
 0x47315c => {
  { cpu.sub32(cpu.esi, cpu.edi); }
  if cpu.zf { pc = 0x473271; continue; }
  pc = 0x473164; continue;
 }
 0x473164 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x8u32.wrapping_add(cpu.edx))); }
  if !cpu.zf { pc = 0x4731cd; continue; }
  pc = 0x47316c; continue;
 }
 0x47316c => {
  { cpu.sub32(cpu.edi, 0x20u32); }
  if (cpu.sf == cpu.of) { pc = 0x47319c; continue; }
  pc = 0x473171; continue;
 }
 0x473171 => {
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
  if !cpu.zf { pc = 0x4731ca; continue; }
  pc = 0x473192; continue;
 }
 0x473192 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)) & cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x4731cd; continue;
 }
 0x47319c => {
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
  if !cpu.zf { pc = 0x4731ca; continue; }
  pc = 0x4731bf; continue;
 }
 0x4731bf => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)) & cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  pc = 0x4731cd; continue;
 }
 0x4731ca => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  pc = 0x4731cd; continue;
 }
 0x4731cd => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { cpu.sub32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  if cpu.zf { pc = 0x47327d; continue; }
  pc = 0x4731e9; continue;
 }
 0x4731e9 => {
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
  if !cpu.zf { pc = 0x47326e; continue; }
  pc = 0x47320a; continue;
 }
 0x47320a => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub32(cpu.esi, 0x20u32); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xbu32.wrapping_add(cpu.ebp), v); }
  if (cpu.sf == cpu.of) { pc = 0x47323f; continue; }
  pc = 0x473216; continue;
 }
 0x473216 => {
  { let v: u8 = cpu.inc8((cpu.ecx as u8)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8(cpu.r8(0xbu32.wrapping_add(cpu.ebp)), 0x0u8); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x4u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  if !cpu.zf { pc = 0x47322d; continue; }
  pc = 0x473222; continue;
 }
 0x473222 => {
  { let v: u32 = 0x80000000u32; cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.edi, (cpu.ecx & 0xff)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)) | cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x47322d; continue;
 }
 0x47322d => {
  { let v: u32 = 0x80000000u32; cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.edi, (cpu.ecx & 0xff)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4))) | cpu.edi; cpu.w32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x47326e; continue;
 }
 0x47323f => {
  { let v: u8 = cpu.inc8((cpu.ecx as u8)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8(cpu.r8(0xbu32.wrapping_add(cpu.ebp)), 0x0u8); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x4u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  if !cpu.zf { pc = 0x473258; continue; }
  pc = 0x47324b; continue;
 }
 0x47324b => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.edi, (cpu.ecx & 0xff)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)) | cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  pc = 0x473258; continue;
 }
 0x473258 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.esi = v; }
  { let v: u32 = cpu.shr32(cpu.esi, (cpu.ecx & 0xff)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)) | cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x47326e; continue;
 }
 0x47326e => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  pc = 0x473271; continue;
 }
 0x473271 => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x473280; continue; }
  pc = 0x473275; continue;
 }
 0x473275 => {
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(1)), v); }
  pc = 0x473280; continue;
 }
 0x47327d => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  pc = 0x473280; continue;
 }
 0x473280 => {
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
  if !cpu.zf { pc = 0x4732b6; continue; }
  pc = 0x47329c; continue;
 }
 0x47329c => {
  { cpu.sub32(cpu.ebx, cpu.r32(0x48adf4u32)); }
  if !cpu.zf { pc = 0x4732b6; continue; }
  pc = 0x4732a4; continue;
 }
 0x4732a4 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x48adecu32)); }
  if !cpu.zf { pc = 0x4732b6; continue; }
  pc = 0x4732af; continue;
 }
 0x4732af => {
  { let v: u32 = cpu.and32(cpu.r32(0x48adf4u32), 0x0u32); cpu.w32(0x48adf4u32, v); }
  pc = 0x4732b6; continue;
 }
 0x4732b6 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.edx); cpu.eax = v; }
  pc = 0x4732be; continue;
 }
 0x4732be => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004732c3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4732c3); }
 let mut pc: u32 = 0x4732c3;
 loop { match pc {
 0x4732c3 => {
  { let v: u32 = cpu.r32(0x48adf8u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x48ade8u32); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.zf { pc = 0x473306; continue; }
  pc = 0x4732d6; continue;
 }
 0x4732d6 => {
  { let v: u32 = 0x50u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x48adfcu32); cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x48ae00u32); cpu.push(v); }
  let t = cpu.r32(0x479148u32); cpu.push(0x4732f1); cpu.call(t);
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x473356; continue; }
  pc = 0x4732f5; continue;
 }
 0x4732f5 => {
  { let v: u32 = cpu.r32(0x48ade8u32).wrapping_add(0x10u32); cpu.w32(0x48ade8u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x48adfcu32, v); }
  { let v: u32 = cpu.r32(0x48adf8u32); cpu.eax = v; }
  pc = 0x473306; continue;
 }
 0x473306 => {
  { let v: u32 = cpu.r32(0x48adfcu32); cpu.ecx = v; }
  { let v = 0x41c4u32; cpu.push(v); }
  { let v = 0x8u32; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v = cpu.r32(0x48ae00u32); cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.esi = v; }
  let t = cpu.r32(0x479150u32); cpu.push(0x473325); cpu.call(t);
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  if cpu.zf { pc = 0x473356; continue; }
  pc = 0x47332c; continue;
 }
 0x47332c => {
  { let v = 0x4u32; cpu.push(v); }
  { let v = 0x2000u32; cpu.push(v); }
  { let v = 0x100000u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0x4791a0u32); cpu.push(0x47333f); cpu.call(t);
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  if !cpu.zf { pc = 0x47335a; continue; }
  pc = 0x473346; continue;
 }
 0x473346 => {
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x48ae00u32); cpu.push(v); }
  let t = cpu.r32(0x47914cu32); cpu.push(0x473356); cpu.call(t);
  pc = 0x473356; continue;
 }
 0x473356 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x473371; continue;
 }
 0x47335a => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)) | 0xffffffffu32; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0x48adf8u32)); cpu.w32(0x48adf8u32, v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0xffffffffu32); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x473371; continue;
 }
 0x473371 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00473374(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x473374); }
 let mut pc: u32 = 0x473374;
 loop { match pc {
 0x473374 => {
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
  pc = 0x473386; continue;
 }
 0x473386 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x47338f; continue; }
  pc = 0x47338a; continue;
 }
 0x47338a => {
  { let v: u32 = cpu.shl32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  pc = 0x473386; continue;
 }
 0x47338f => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v = 0x3fu32; cpu.push(v); }
  { let v: u32 = cpu.imul2_32(cpu.eax, 0x204u32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  { let v: u32 = 0x144u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4733a4; continue;
 }
 0x4733a4 => {
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax.wrapping_add(0x8u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  if !cpu.zf { pc = 0x4733a4; continue; }
  pc = 0x4733b0; continue;
 }
 0x4733b0 => {
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v = 0x4u32; cpu.push(v); }
  { let v: u32 = cpu.shl32(cpu.edi, 15u32); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.r32(0xcu32.wrapping_add(cpu.ecx))); cpu.edi = v; }
  { let v = 0x1000u32; cpu.push(v); }
  { let v = 0x8000u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0x4791a0u32); cpu.push(0x4733cb); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4733d7; continue; }
  pc = 0x4733cf; continue;
 }
 0x4733cf => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x47346a; continue;
 }
 0x4733d7 => {
  { let v: u32 = 0x7000u32.wrapping_add(cpu.edi); cpu.edx = v; }
  { cpu.sub32(cpu.edi, cpu.edx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x47341d; continue; }
  pc = 0x4733e1; continue;
 }
 0x4733e1 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.edi); cpu.eax = v; }
  pc = 0x4733e4; continue;
 }
 0x4733e4 => {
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
  if (cpu.cf || cpu.zf) { pc = 0x4733e4; continue; }
  pc = 0x47341d; continue;
 }
 0x47341d => {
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
  if !cpu.zf { pc = 0x47345a; continue; }
  pc = 0x473457; continue;
 }
 0x473457 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)) | cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  pc = 0x47345a; continue;
 }
 0x47345a => {
  { let v: u32 = 0x80000000u32; cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.edx, (cpu.ecx & 0xff)); cpu.edx = v; }
  { let v: u32 = !cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.and32(cpu.r32(0x8u32.wrapping_add(cpu.eax)), cpu.edx); cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  pc = 0x47346a; continue;
 }
 0x47346a => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0047346f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x47346f); }
 let mut pc: u32 = 0x47346f;
 loop { match pc {
 0x47346f => {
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
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x47361d; continue; }
  pc = 0x4734be; continue;
 }
 0x4734be => {
  { cpu.and8((cpu.ebx as u8), 0x1u8); }
  if !cpu.zf { pc = 0x473616; continue; }
  pc = 0x4734c7; continue;
 }
 0x4734c7 => {
  { let v: u32 = cpu.ebx.wrapping_add(cpu.ecx); cpu.ebx = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x473616; continue; }
  pc = 0x4734d1; continue;
 }
 0x4734d1 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 4u32); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x3fu32); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  if (cpu.cf || cpu.zf) { pc = 0x4734e6; continue; }
  pc = 0x4734e0; continue;
 }
 0x4734e0 => {
  { let v = 0x3fu32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4734e6; continue;
 }
 0x4734e6 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.r32(0x8u32.wrapping_add(cpu.edi))); }
  if !cpu.zf { pc = 0x473536; continue; }
  pc = 0x4734ee; continue;
 }
 0x4734ee => {
  { cpu.sub32(cpu.ecx, 0x20u32); }
  if !cpu.cf { pc = 0x473512; continue; }
  pc = 0x4734f3; continue;
 }
 0x4734f3 => {
  { let v: u32 = 0x80000000u32; cpu.ebx = v; }
  { let v: u32 = cpu.shr32(cpu.ebx, (cpu.ecx & 0xff)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = !cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4))) & cpu.ebx; cpu.w32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  { let v: u8 = cpu.dec8(cpu.r8(0x0u32.wrapping_add(cpu.ecx))); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  if !cpu.zf { pc = 0x473536; continue; }
  pc = 0x47350b; continue;
 }
 0x47350b => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) & cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x473536; continue;
 }
 0x473512 => {
  { let v: u32 = cpu.ecx.wrapping_add(0xffffffe0u32); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.ebx = v; }
  { let v: u32 = cpu.shr32(cpu.ebx, (cpu.ecx & 0xff)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = !cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4))) & cpu.ebx; cpu.w32(0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  { let v: u8 = cpu.dec8(cpu.r8(0x0u32.wrapping_add(cpu.ecx))); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  if !cpu.zf { pc = 0x473536; continue; }
  pc = 0x473530; continue;
 }
 0x473530 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)) & cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  pc = 0x473536; continue;
 }
 0x473536 => {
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
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x473604; continue; }
  pc = 0x47355a; continue;
 }
 0x47355a => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.edi, 4u32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.ecx = v; }
  { cpu.sub32(cpu.edi, 0x3fu32); }
  if (cpu.cf || cpu.zf) { pc = 0x473570; continue; }
  pc = 0x47356d; continue;
 }
 0x47356d => {
  { let v = 0x3fu32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x473570; continue;
 }
 0x473570 => {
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
  if !cpu.zf { pc = 0x4735f2; continue; }
  pc = 0x473596; continue;
 }
 0x473596 => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub32(cpu.edi, 0x20u32); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x13u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.inc8((cpu.ecx as u8)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x4u32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  if !cpu.cf { pc = 0x4735c9; continue; }
  pc = 0x4735a8; continue;
 }
 0x4735a8 => {
  { cpu.sub8(cpu.r8(0x13u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x4735bc; continue; }
  pc = 0x4735ae; continue;
 }
 0x4735ae => {
  { let v: u32 = 0x80000000u32; cpu.ebx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.ebx, (cpu.ecx & 0xff)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x4735bc; continue;
 }
 0x4735bc => {
  { let v: u32 = 0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0x80000000u32; cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  pc = 0x4735ee; continue;
 }
 0x4735c9 => {
  { cpu.sub8(cpu.r8(0x13u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x4735df; continue; }
  pc = 0x4735cf; continue;
 }
 0x4735cf => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.ebx = v; }
  { let v: u32 = cpu.shr32(cpu.ebx, (cpu.ecx & 0xff)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)) | cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  pc = 0x4735df; continue;
 }
 0x4735df => {
  { let v: u32 = 0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.edx = v; }
  pc = 0x4735ee; continue;
 }
 0x4735ee => {
  { let v: u32 = cpu.shr32(cpu.edx, (cpu.ecx & 0xff)); cpu.edx = v; }
  { let v: u32 = cpu.or32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x4735f2; continue;
 }
 0x4735f2 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.edx).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  pc = 0x473607; continue;
 }
 0x473604 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  pc = 0x473607; continue;
 }
 0x473607 => {
  { let v: u32 = 0x1u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.edx).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  pc = 0x47375d; continue;
 }
 0x473616 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x473760; continue;
 }
 0x47361d => {
  if (cpu.sf == cpu.of) { pc = 0x47375d; continue; }
  pc = 0x473623; continue;
 }
 0x473623 => {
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
  if (cpu.cf || cpu.zf) { pc = 0x473648; continue; }
  pc = 0x473645; continue;
 }
 0x473645 => {
  { let v = 0x3fu32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x473648; continue;
 }
 0x473648 => {
  { cpu.and8(cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x1u8); }
  if !cpu.zf { pc = 0x4736d7; continue; }
  pc = 0x473652; continue;
 }
 0x473652 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.sar32(cpu.esi, 4u32); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x3fu32); }
  if (cpu.cf || cpu.zf) { pc = 0x473661; continue; }
  pc = 0x47365e; continue;
 }
 0x47365e => {
  { let v = 0x3fu32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x473661; continue;
 }
 0x473661 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x8u32.wrapping_add(cpu.edi))); }
  if !cpu.zf { pc = 0x4736b0; continue; }
  pc = 0x473669; continue;
 }
 0x473669 => {
  { cpu.sub32(cpu.esi, 0x20u32); }
  if !cpu.cf { pc = 0x47368c; continue; }
  pc = 0x47366e; continue;
 }
 0x47366e => {
  { let v: u32 = 0x80000000u32; cpu.ebx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.ebx, (cpu.ecx & 0xff)); cpu.ebx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.esi = v; }
  { let v: u32 = !cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4))) & cpu.ebx; cpu.w32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  { let v: u8 = cpu.dec8(cpu.r8(0x0u32.wrapping_add(cpu.esi))); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  if !cpu.zf { pc = 0x4736ad; continue; }
  pc = 0x473685; continue;
 }
 0x473685 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) & cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x4736ad; continue;
 }
 0x47368c => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.ebx = v; }
  { let v: u32 = cpu.shr32(cpu.ebx, (cpu.ecx & 0xff)); cpu.ebx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = !cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4))) & cpu.ebx; cpu.w32(0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  { let v: u8 = cpu.dec8(cpu.r8(0x0u32.wrapping_add(cpu.ecx))); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  if !cpu.zf { pc = 0x4736ad; continue; }
  pc = 0x4736a7; continue;
 }
 0x4736a7 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)) & cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  pc = 0x4736ad; continue;
 }
 0x4736ad => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  pc = 0x4736b0; continue;
 }
 0x4736b0 => {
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
  if (cpu.cf || cpu.zf) { pc = 0x4736d7; continue; }
  pc = 0x4736d4; continue;
 }
 0x4736d4 => {
  { let v = 0x3fu32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x4736d7; continue;
 }
 0x4736d7 => {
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
  if !cpu.zf { pc = 0x473754; continue; }
  pc = 0x4736f8; continue;
 }
 0x4736f8 => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub32(cpu.esi, 0x20u32); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xfu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.inc8((cpu.ecx as u8)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x4u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  if !cpu.cf { pc = 0x47372b; continue; }
  pc = 0x47370a; continue;
 }
 0x47370a => {
  { cpu.sub8(cpu.r8(0xfu32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x47371e; continue; }
  pc = 0x473710; continue;
 }
 0x473710 => {
  { let v: u32 = 0x80000000u32; cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.edi, (cpu.ecx & 0xff)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x47371e; continue;
 }
 0x47371e => {
  { let v: u32 = 0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0x80000000u32; cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  pc = 0x473750; continue;
 }
 0x47372b => {
  { cpu.sub8(cpu.r8(0xfu32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x473741; continue; }
  pc = 0x473731; continue;
 }
 0x473731 => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.edi, (cpu.ecx & 0xff)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)) | cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  pc = 0x473741; continue;
 }
 0x473741 => {
  { let v: u32 = 0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.edx = v; }
  pc = 0x473750; continue;
 }
 0x473750 => {
  { let v: u32 = cpu.shr32(cpu.edx, (cpu.ecx & 0xff)); cpu.edx = v; }
  { let v: u32 = cpu.or32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x473754; continue;
 }
 0x473754 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(1)), v); }
  pc = 0x47375d; continue;
 }
 0x47375d => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x473760; continue;
 }
 0x473760 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
