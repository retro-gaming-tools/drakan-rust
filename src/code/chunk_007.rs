#![allow(warnings)]
use recomp_runtime::Cpu;
use super::*;

pub fn f_00473770(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x473770); }
 let mut pc: u32 = 0x473770;
 loop { match pc {
 0x473770 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x473792; continue; }
  pc = 0x47377a; continue;
 }
 0x47377a => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v = cpu.ecx; cpu.div32(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.div32(v); }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  pc = 0x4737d3; continue;
 }
 0x473792 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  pc = 0x4737a0; continue;
 }
 0x4737a0 => {
  { let v: u32 = cpu.shr32(cpu.ecx, 1u32); cpu.ecx = v; }
  { let v: u32 = cpu.rcr32(cpu.ebx, 1u32); cpu.ebx = v; }
  { let v: u32 = cpu.shr32(cpu.edx, 1u32); cpu.edx = v; }
  { let v: u32 = cpu.rcr32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.ecx, cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { pc = 0x4737a0; continue; }
  pc = 0x4737ac; continue;
 }
 0x4737ac => {
  { let v = cpu.ebx; cpu.div32(v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.mul32(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.mul32(v); }
  { let v: u32 = cpu.add32(cpu.edx, cpu.ecx); cpu.edx = v; }
  if cpu.cf { pc = 0x4737ce; continue; }
  pc = 0x4737c0; continue;
 }
 0x4737c0 => {
  { cpu.sub32(cpu.edx, cpu.r32(0x10u32.wrapping_add(cpu.esp))); }
  if (!cpu.cf && !cpu.zf) { pc = 0x4737ce; continue; }
  pc = 0x4737c6; continue;
 }
 0x4737c6 => {
  if cpu.cf { pc = 0x4737cf; continue; }
  pc = 0x4737c8; continue;
 }
 0x4737c8 => {
  { cpu.sub32(cpu.eax, cpu.r32(0xcu32.wrapping_add(cpu.esp))); }
  if (cpu.cf || cpu.zf) { pc = 0x4737cf; continue; }
  pc = 0x4737ce; continue;
 }
 0x4737ce => {
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  pc = 0x4737cf; continue;
 }
 0x4737cf => {
  { let v: u32 = cpu.xor32(cpu.edx, cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x4737d3; continue;
 }
 0x4737d3 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004737e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4737e0); }
 let mut pc: u32 = 0x4737e0;
 loop { match pc {
 0x4737e0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x473801; continue; }
  pc = 0x4737e9; continue;
 }
 0x4737e9 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v = cpu.ecx; cpu.div32(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.div32(v); }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.xor32(cpu.edx, cpu.edx); cpu.edx = v; }
  pc = 0x473851; continue;
 }
 0x473801 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  pc = 0x47380f; continue;
 }
 0x47380f => {
  { let v: u32 = cpu.shr32(cpu.ecx, 1u32); cpu.ecx = v; }
  { let v: u32 = cpu.rcr32(cpu.ebx, 1u32); cpu.ebx = v; }
  { let v: u32 = cpu.shr32(cpu.edx, 1u32); cpu.edx = v; }
  { let v: u32 = cpu.rcr32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.ecx, cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { pc = 0x47380f; continue; }
  pc = 0x47381b; continue;
 }
 0x47381b => {
  { let v = cpu.ebx; cpu.div32(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.mul32(v); }
  { let a = cpu.ecx; let b = cpu.eax; { let v: u32 = b; cpu.ecx = v; } { let v: u32 = a; cpu.eax = v; } }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.mul32(v); }
  { let v: u32 = cpu.add32(cpu.edx, cpu.ecx); cpu.edx = v; }
  if cpu.cf { pc = 0x47383a; continue; }
  pc = 0x47382c; continue;
 }
 0x47382c => {
  { cpu.sub32(cpu.edx, cpu.r32(0xcu32.wrapping_add(cpu.esp))); }
  if (!cpu.cf && !cpu.zf) { pc = 0x47383a; continue; }
  pc = 0x473832; continue;
 }
 0x473832 => {
  if cpu.cf { pc = 0x473842; continue; }
  pc = 0x473834; continue;
 }
 0x473834 => {
  { cpu.sub32(cpu.eax, cpu.r32(0x8u32.wrapping_add(cpu.esp))); }
  if (cpu.cf || cpu.zf) { pc = 0x473842; continue; }
  pc = 0x47383a; continue;
 }
 0x47383a => {
  { let v: u32 = cpu.sub32(cpu.eax, cpu.r32(0x10u32.wrapping_add(cpu.esp))); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.edx, cpu.r32(0x14u32.wrapping_add(cpu.esp))); cpu.edx = v; }
  pc = 0x473842; continue;
 }
 0x473842 => {
  { let v: u32 = cpu.sub32(cpu.eax, cpu.r32(0x8u32.wrapping_add(cpu.esp))); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.edx, cpu.r32(0xcu32.wrapping_add(cpu.esp))); cpu.edx = v; }
  { let v: u32 = cpu.neg32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.edx, 0x0u32); cpu.edx = v; }
  pc = 0x473851; continue;
 }
 0x473851 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00473860(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x473860); }
 let mut pc: u32 = 0x473860;
 loop { match pc {
 0x473860 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.or32(cpu.ecx, cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  if !cpu.zf { pc = 0x473879; continue; }
  pc = 0x473870; continue;
 }
 0x473870 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.mul32(v); }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 0x473879 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.mul32(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.mul32(v); }
  { let v: u32 = cpu.ebx.wrapping_add(cpu.eax); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.mul32(v); }
  { let v: u32 = cpu.add32(cpu.edx, cpu.ebx); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004738b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4738b0); }
 let mut pc: u32 = 0x4738b0;
 loop { match pc {
 0x4738a0 => {
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4738b0 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x8u32.wrapping_add(cpu.esp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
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
pub fn f_0047396c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x47396c); }
 let mut pc: u32 = 0x47396c;
 loop { match pc {
 0x47396c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x473977); f_0046ea13(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v = cpu.r32(0x50u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x473984); f_00473aaa(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x473a9d; continue; }
  pc = 0x47398e; continue;
 }
 0x47398e => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x473a9d; continue; }
  pc = 0x47399c; continue;
 }
 0x47399c => {
  { cpu.sub32(cpu.ebx, 0x5u32); }
  if !cpu.zf { pc = 0x4739ad; continue; }
  pc = 0x4739a1; continue;
 }
 0x4739a1 => {
  { let v: u32 = cpu.and32(cpu.r32(0x8u32.wrapping_add(cpu.eax)), 0x0u32); cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x473aa6; continue;
 }
 0x4739ad => {
  { cpu.sub32(cpu.ebx, 0x1u32); }
  if cpu.zf { pc = 0x473a98; continue; }
  pc = 0x4739b6; continue;
 }
 0x4739b6 => {
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x54u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if !cpu.zf { pc = 0x473a8a; continue; }
  pc = 0x4739ce; continue;
 }
 0x4739ce => {
  { let v: u32 = cpu.r32(0x482e78u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x482e7cu32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.edx); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.sub32(cpu.edx, cpu.ecx); }
  if (cpu.sf == cpu.of) { pc = 0x473a08; continue; }
  pc = 0x4739e1; continue;
 }
 0x4739e1 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.edx.wrapping_mul(2)); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 2u32); cpu.ecx = v; }
  pc = 0x4739e7; continue;
 }
 0x4739e7 => {
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0xcu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.edi.wrapping_mul(1))) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.edi.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x482e78u32); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x482e7cu32); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(cpu.edi); cpu.ebx = v; }
  { cpu.sub32(cpu.edx, cpu.ebx); }
  if (cpu.sf != cpu.of) { pc = 0x4739e7; continue; }
  pc = 0x473a05; continue;
 }
 0x473a05 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  pc = 0x473a08; continue;
 }
 0x473a08 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x58u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { cpu.sub32(cpu.eax, 0xc000008eu32); }
  if !cpu.zf { pc = 0x473a1d; continue; }
  pc = 0x473a14; continue;
 }
 0x473a14 => {
  { let v: u32 = 0x83u32; cpu.w32(0x58u32.wrapping_add(cpu.esi), v); }
  pc = 0x473a7b; continue;
 }
 0x473a1d => {
  { cpu.sub32(cpu.eax, 0xc0000090u32); }
  if !cpu.zf { pc = 0x473a2d; continue; }
  pc = 0x473a24; continue;
 }
 0x473a24 => {
  { let v: u32 = 0x81u32; cpu.w32(0x58u32.wrapping_add(cpu.esi), v); }
  pc = 0x473a7b; continue;
 }
 0x473a2d => {
  { cpu.sub32(cpu.eax, 0xc0000091u32); }
  if !cpu.zf { pc = 0x473a3d; continue; }
  pc = 0x473a34; continue;
 }
 0x473a34 => {
  { let v: u32 = 0x84u32; cpu.w32(0x58u32.wrapping_add(cpu.esi), v); }
  pc = 0x473a7b; continue;
 }
 0x473a3d => {
  { cpu.sub32(cpu.eax, 0xc0000093u32); }
  if !cpu.zf { pc = 0x473a4d; continue; }
  pc = 0x473a44; continue;
 }
 0x473a44 => {
  { let v: u32 = 0x85u32; cpu.w32(0x58u32.wrapping_add(cpu.esi), v); }
  pc = 0x473a7b; continue;
 }
 0x473a4d => {
  { cpu.sub32(cpu.eax, 0xc000008du32); }
  if !cpu.zf { pc = 0x473a5d; continue; }
  pc = 0x473a54; continue;
 }
 0x473a54 => {
  { let v: u32 = 0x82u32; cpu.w32(0x58u32.wrapping_add(cpu.esi), v); }
  pc = 0x473a7b; continue;
 }
 0x473a5d => {
  { cpu.sub32(cpu.eax, 0xc000008fu32); }
  if !cpu.zf { pc = 0x473a6d; continue; }
  pc = 0x473a64; continue;
 }
 0x473a64 => {
  { let v: u32 = 0x86u32; cpu.w32(0x58u32.wrapping_add(cpu.esi), v); }
  pc = 0x473a7b; continue;
 }
 0x473a6d => {
  { cpu.sub32(cpu.eax, 0xc0000092u32); }
  if !cpu.zf { pc = 0x473a7b; continue; }
  pc = 0x473a74; continue;
 }
 0x473a74 => {
  { let v: u32 = 0x8au32; cpu.w32(0x58u32.wrapping_add(cpu.esi), v); }
  pc = 0x473a7b; continue;
 }
 0x473a7b => {
  { let v = cpu.r32(0x58u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = 0x8u32; cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x473a82); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x58u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x473a92; continue;
 }
 0x473a8a => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)) & 0x0u32; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x473a91); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x473a92; continue;
 }
 0x473a92 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x54u32.wrapping_add(cpu.esi), v); }
  pc = 0x473a98; continue;
 }
 0x473a98 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x473aa6; continue;
 }
 0x473a9d => {
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x4791a8u32); cpu.push(0x473aa6); cpu.call(t);
  pc = 0x473aa6; continue;
 }
 0x473aa6 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00473aaa(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x473aaa); }
 let mut pc: u32 = 0x473aaa;
 loop { match pc {
 0x473aaa => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x482e84u32); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edx)), cpu.esi); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  if cpu.zf { pc = 0x473ad1; continue; }
  pc = 0x473ac0; continue;
 }
 0x473ac0 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.edi.wrapping_mul(4)); cpu.edi = v; }
  pc = 0x473ac6; continue;
 }
 0x473ac6 => {
  { let v: u32 = cpu.eax.wrapping_add(0xcu32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if !cpu.cf { pc = 0x473ad1; continue; }
  pc = 0x473acd; continue;
 }
 0x473acd => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), cpu.esi); }
  if !cpu.zf { pc = 0x473ac6; continue; }
  pc = 0x473ad1; continue;
 }
 0x473ad1 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.cf { pc = 0x473adf; continue; }
  pc = 0x473adb; continue;
 }
 0x473adb => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), cpu.esi); }
  if cpu.zf { pc = 0x473ae1; continue; }
  pc = 0x473adf; continue;
 }
 0x473adf => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x473ae1; continue;
 }
 0x473ae1 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00473ae4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x473ae4); }
 let mut pc: u32 = 0x473ae4;
 loop { match pc {
 0x473ae4 => {
  { cpu.sub32(cpu.r32(0x48bf48u32), 0x0u32); }
  if !cpu.zf { pc = 0x473af2; continue; }
  pc = 0x473aed; continue;
 }
 0x473aed => {
  cpu.push(0x473af2); f_004744d8(cpu);
  pc = 0x473af2; continue;
 }
 0x473af2 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x48bf54u32); cpu.esi = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0x22u8); }
  if !cpu.zf { pc = 0x473b24; continue; }
  pc = 0x473aff; continue;
 }
 0x473aff => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub8((cpu.eax as u8), 0x22u8); }
  if cpu.zf { pc = 0x473b1c; continue; }
  pc = 0x473b07; continue;
 }
 0x473b07 => {
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x473b1c; continue; }
  pc = 0x473b0b; continue;
 }
 0x473b0b => {
  { let v: u32 = (cpu.eax as u8) as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x473b14); f_00475b2d(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x473aff; continue; }
  pc = 0x473b19; continue;
 }
 0x473b19 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x473aff; continue;
 }
 0x473b1c => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.esi)), 0x22u8); }
  if !cpu.zf { pc = 0x473b2e; continue; }
  pc = 0x473b21; continue;
 }
 0x473b21 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x473b2e; continue;
 }
 0x473b24 => {
  { cpu.sub8((cpu.eax as u8), 0x20u8); }
  if (cpu.cf || cpu.zf) { pc = 0x473b2e; continue; }
  pc = 0x473b28; continue;
 }
 0x473b28 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.esi)), 0x20u8); }
  if (!cpu.cf && !cpu.zf) { pc = 0x473b28; continue; }
  pc = 0x473b2e; continue;
 }
 0x473b2e => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x473b38; continue; }
  pc = 0x473b34; continue;
 }
 0x473b34 => {
  { cpu.sub8((cpu.eax as u8), 0x20u8); }
  if (cpu.cf || cpu.zf) { pc = 0x473b21; continue; }
  pc = 0x473b38; continue;
 }
 0x473b38 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00473b3c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x473b3c); }
 let mut pc: u32 = 0x473b3c;
 loop { match pc {
 0x473b3c => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0x48bf48u32), cpu.ebx); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.zf { pc = 0x473b4e; continue; }
  pc = 0x473b49; continue;
 }
 0x473b49 => {
  cpu.push(0x473b4e); f_004744d8(cpu);
  pc = 0x473b4e; continue;
 }
 0x473b4e => {
  { let v: u32 = cpu.r32(0x48a624u32); cpu.esi = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x473b56; continue;
 }
 0x473b56 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x473b6e; continue; }
  pc = 0x473b5c; continue;
 }
 0x473b5c => {
  { cpu.sub8((cpu.eax as u8), 0x3du8); }
  if cpu.zf { pc = 0x473b61; continue; }
  pc = 0x473b60; continue;
 }
 0x473b60 => {
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x473b61; continue;
 }
 0x473b61 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x473b67); f_0046d830(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.esi = v; }
  pc = 0x473b56; continue;
 }
 0x473b6e => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.edi.wrapping_mul(4)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x473b7b); f_0046c00f(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  { let v: u32 = cpu.esi; cpu.w32(0x48a650u32, v); }
  if !cpu.zf { pc = 0x473b90; continue; }
  pc = 0x473b88; continue;
 }
 0x473b88 => {
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x473b8f); f_0046c568(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x473b90; continue;
 }
 0x473b90 => {
  { let v: u32 = cpu.r32(0x48a624u32); cpu.edi = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edi)), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x473bd3; continue; }
  pc = 0x473b9a; continue;
 }
 0x473b9a => {
  { let v = cpu.ebp; cpu.push(v); }
  pc = 0x473b9b; continue;
 }
 0x473b9b => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x473ba1); f_0046d830(cpu);
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edi)), 0x3du8); }
  if cpu.zf { pc = 0x473bcc; continue; }
  pc = 0x473baa; continue;
 }
 0x473baa => {
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x473bb0); f_0046c00f(cpu);
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  if !cpu.zf { pc = 0x473bbf; continue; }
  pc = 0x473bb7; continue;
 }
 0x473bb7 => {
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x473bbe); f_0046c568(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x473bbf; continue;
 }
 0x473bbf => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x473bc7); f_00474e60(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x473bcc; continue;
 }
 0x473bcc => {
  { let v: u32 = cpu.edi.wrapping_add(cpu.ebp); cpu.edi = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edi)), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x473b9b; continue; }
  pc = 0x473bd2; continue;
 }
 0x473bd2 => {
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  pc = 0x473bd3; continue;
 }
 0x473bd3 => {
  { let v = cpu.r32(0x48a624u32); cpu.push(v); }
  cpu.push(0x473bde); f_0046c09b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x48a624u32, v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x48bf44u32, v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00473bf5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x473bf5); }
 let mut pc: u32 = 0x473bf5;
 loop { match pc {
 0x473bf5 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0x48bf48u32), cpu.ebx); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.zf { pc = 0x473c0c; continue; }
  pc = 0x473c07; continue;
 }
 0x473c07 => {
  cpu.push(0x473c0c); f_004744d8(cpu);
  pc = 0x473c0c; continue;
 }
 0x473c0c => {
  { let v: u32 = 0x48a714u32; cpu.esi = v; }
  { let v = 0x104u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x4791acu32); cpu.push(0x473c1e); cpu.call(t);
  { let v: u32 = cpu.r32(0x48bf54u32); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x48a660u32, v); }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x473c31; continue; }
  pc = 0x473c2f; continue;
 }
 0x473c2f => {
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x473c31; continue;
 }
 0x473c31 => {
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x473c41); f_00473c8e(cpu);
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x473c50); f_0046c00f(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x18u32); cpu.esp = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if !cpu.zf { pc = 0x473c61; continue; }
  pc = 0x473c59; continue;
 }
 0x473c59 => {
  { let v = 0x8u32; cpu.push(v); }
  cpu.push(0x473c60); f_0046c568(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x473c61; continue;
 }
 0x473c61 => {
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x473c77); f_00473c8e(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x48a648u32, v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x48a644u32, v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00473c8e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x473c8e); }
 let mut pc: u32 = 0x473c8e;
 loop { match pc {
 0x473c8e => {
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
  if cpu.zf { pc = 0x473cb8; continue; }
  pc = 0x473cb0; continue;
 }
 0x473cb0 => {
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x473cb8; continue;
 }
 0x473cb8 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x22u8); }
  if !cpu.zf { pc = 0x473d01; continue; }
  pc = 0x473cbd; continue;
 }
 0x473cbd => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8((cpu.edx as u8), 0x22u8); }
  if cpu.zf { pc = 0x473cef; continue; }
  pc = 0x473cc6; continue;
 }
 0x473cc6 => {
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x473cef; continue; }
  pc = 0x473cca; continue;
 }
 0x473cca => {
  { let v: u32 = (cpu.edx as u8) as u32; cpu.edx = v; }
  { cpu.and8(cpu.r8(0x48ace1u32.wrapping_add(cpu.edx)), 0x4u8); }
  if cpu.zf { pc = 0x473ce2; continue; }
  pc = 0x473cd6; continue;
 }
 0x473cd6 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x473ce2; continue; }
  pc = 0x473cdc; continue;
 }
 0x473cdc => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x473ce2; continue;
 }
 0x473ce2 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x473cbd; continue; }
  pc = 0x473ce8; continue;
 }
 0x473ce8 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x473cbd; continue;
 }
 0x473cef => {
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x473cf9; continue; }
  pc = 0x473cf5; continue;
 }
 0x473cf5 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) & 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x473cf9; continue;
 }
 0x473cf9 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x22u8); }
  if !cpu.zf { pc = 0x473d44; continue; }
  pc = 0x473cfe; continue;
 }
 0x473cfe => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x473d44; continue;
 }
 0x473d01 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x473d0c; continue; }
  pc = 0x473d07; continue;
 }
 0x473d07 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x473d0c; continue;
 }
 0x473d0c => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = (cpu.edx as u8) as u32; cpu.ebx = v; }
  { cpu.and8(cpu.r8(0x48ace1u32.wrapping_add(cpu.ebx)), 0x4u8); }
  if cpu.zf { pc = 0x473d27; continue; }
  pc = 0x473d1b; continue;
 }
 0x473d1b => {
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x473d26; continue; }
  pc = 0x473d21; continue;
 }
 0x473d21 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x473d26; continue;
 }
 0x473d26 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x473d27; continue;
 }
 0x473d27 => {
  { cpu.sub8((cpu.edx as u8), 0x20u8); }
  if cpu.zf { pc = 0x473d35; continue; }
  pc = 0x473d2c; continue;
 }
 0x473d2c => {
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x473d39; continue; }
  pc = 0x473d30; continue;
 }
 0x473d30 => {
  { cpu.sub8((cpu.edx as u8), 0x9u8); }
  if !cpu.zf { pc = 0x473d01; continue; }
  pc = 0x473d35; continue;
 }
 0x473d35 => {
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if !cpu.zf { pc = 0x473d3c; continue; }
  pc = 0x473d39; continue;
 }
 0x473d39 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  pc = 0x473d44; continue;
 }
 0x473d3c => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x473d44; continue; }
  pc = 0x473d40; continue;
 }
 0x473d40 => {
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.esi)) & 0x0u8; cpu.w8(0xffffffffu32.wrapping_add(cpu.esi), v); }
  pc = 0x473d44; continue;
 }
 0x473d44 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0x18u32.wrapping_add(cpu.ebp), v); }
  pc = 0x473d48; continue;
 }
 0x473d48 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); }
  if cpu.zf { pc = 0x473e31; continue; }
  pc = 0x473d51; continue;
 }
 0x473d51 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), 0x20u8); }
  if cpu.zf { pc = 0x473d5d; continue; }
  pc = 0x473d58; continue;
 }
 0x473d58 => {
  { cpu.sub8((cpu.edx as u8), 0x9u8); }
  if !cpu.zf { pc = 0x473d60; continue; }
  pc = 0x473d5d; continue;
 }
 0x473d5d => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x473d51; continue;
 }
 0x473d60 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); }
  if cpu.zf { pc = 0x473e31; continue; }
  pc = 0x473d69; continue;
 }
 0x473d69 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x473d75; continue; }
  pc = 0x473d6d; continue;
 }
 0x473d6d => {
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x473d75; continue;
 }
 0x473d75 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  pc = 0x473d7a; continue;
 }
 0x473d7a => {
  { let v: u32 = 0x1u32; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x473d83; continue;
 }
 0x473d83 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x5cu8); }
  if !cpu.zf { pc = 0x473d8c; continue; }
  pc = 0x473d88; continue;
 }
 0x473d88 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  pc = 0x473d83; continue;
 }
 0x473d8c => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x22u8); }
  if !cpu.zf { pc = 0x473dbd; continue; }
  pc = 0x473d91; continue;
 }
 0x473d91 => {
  { cpu.and8((cpu.ebx as u8), 0x1u8); }
  if !cpu.zf { pc = 0x473dbb; continue; }
  pc = 0x473d96; continue;
 }
 0x473d96 => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.r32(0x18u32.wrapping_add(cpu.ebp)), cpu.edi); }
  if cpu.zf { pc = 0x473daa; continue; }
  pc = 0x473d9d; continue;
 }
 0x473d9d => {
  { cpu.sub8(cpu.r8(0x1u32.wrapping_add(cpu.eax)), 0x22u8); }
  { let v: u32 = 0x1u32.wrapping_add(cpu.eax); cpu.edx = v; }
  if !cpu.zf { pc = 0x473daa; continue; }
  pc = 0x473da6; continue;
 }
 0x473da6 => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  pc = 0x473dad; continue;
 }
 0x473daa => {
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x473dad; continue;
 }
 0x473dad => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { cpu.sub32(cpu.r32(0x18u32.wrapping_add(cpu.ebp)), cpu.edx); }
  { let v: u8 = (cpu.zf) as u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.ebp), v); }
  pc = 0x473dbb; continue;
 }
 0x473dbb => {
  { let v: u32 = cpu.shr32(cpu.ebx, 1u32); cpu.ebx = v; }
  pc = 0x473dbd; continue;
 }
 0x473dbd => {
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x473dd2; continue; }
  pc = 0x473dc4; continue;
 }
 0x473dc4 => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  pc = 0x473dc5; continue;
 }
 0x473dc5 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x473dcd; continue; }
  pc = 0x473dc9; continue;
 }
 0x473dc9 => {
  { let v: u8 = 0x5cu8; cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x473dcd; continue;
 }
 0x473dcd => {
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  if !cpu.zf { pc = 0x473dc5; continue; }
  pc = 0x473dd2; continue;
 }
 0x473dd2 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x473e22; continue; }
  pc = 0x473dd8; continue;
 }
 0x473dd8 => {
  { cpu.sub32(cpu.r32(0x18u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x473de8; continue; }
  pc = 0x473dde; continue;
 }
 0x473dde => {
  { cpu.sub8((cpu.edx as u8), 0x20u8); }
  if cpu.zf { pc = 0x473e22; continue; }
  pc = 0x473de3; continue;
 }
 0x473de3 => {
  { cpu.sub8((cpu.edx as u8), 0x9u8); }
  if cpu.zf { pc = 0x473e22; continue; }
  pc = 0x473de8; continue;
 }
 0x473de8 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x473e1c; continue; }
  pc = 0x473dee; continue;
 }
 0x473dee => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x473e0b; continue; }
  pc = 0x473df2; continue;
 }
 0x473df2 => {
  { let v: u32 = (cpu.edx as u8) as u32; cpu.ebx = v; }
  { cpu.and8(cpu.r8(0x48ace1u32.wrapping_add(cpu.ebx)), 0x4u8); }
  if cpu.zf { pc = 0x473e04; continue; }
  pc = 0x473dfe; continue;
 }
 0x473dfe => {
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x473e04; continue;
 }
 0x473e04 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x473e1a; continue;
 }
 0x473e0b => {
  { let v: u32 = (cpu.edx as u8) as u32; cpu.edx = v; }
  { cpu.and8(cpu.r8(0x48ace1u32.wrapping_add(cpu.edx)), 0x4u8); }
  if cpu.zf { pc = 0x473e1a; continue; }
  pc = 0x473e17; continue;
 }
 0x473e17 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x473e1a; continue;
 }
 0x473e1a => {
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x473e1c; continue;
 }
 0x473e1c => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x473d7a; continue;
 }
 0x473e22 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x473e2a; continue; }
  pc = 0x473e26; continue;
 }
 0x473e26 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) & 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x473e2a; continue;
 }
 0x473e2a => {
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x473d48; continue;
 }
 0x473e31 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x473e38; continue; }
  pc = 0x473e35; continue;
 }
 0x473e35 => {
  { let v: u32 = cpu.and32(cpu.r32(0x0u32.wrapping_add(cpu.edi)), 0x0u32); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x473e38; continue;
 }
 0x473e38 => {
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
pub fn f_00473e42(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x473e42); }
 let mut pc: u32 = 0x473e42;
 loop { match pc {
 0x473e42 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x48a818u32); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4791c0u32); cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if !cpu.zf { pc = 0x473e90; continue; }
  pc = 0x473e5d; continue;
 }
 0x473e5d => {
  let t = cpu.ebp; cpu.push(0x473e5f); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x473e71; continue; }
  pc = 0x473e65; continue;
 }
 0x473e65 => {
  { let v: u32 = 0x1u32; cpu.w32(0x48a818u32, v); }
  pc = 0x473e99; continue;
 }
 0x473e71 => {
  let t = cpu.r32(0x4791b8u32); cpu.push(0x473e77); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x473f6b; continue; }
  pc = 0x473e81; continue;
 }
 0x473e81 => {
  { let v: u32 = 0x2u32; cpu.w32(0x48a818u32, v); }
  pc = 0x473f1f; continue;
 }
 0x473e90 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x473f1a; continue; }
  pc = 0x473e99; continue;
 }
 0x473e99 => {
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if !cpu.zf { pc = 0x473ea9; continue; }
  pc = 0x473e9d; continue;
 }
 0x473e9d => {
  let t = cpu.ebp; cpu.push(0x473e9f); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x473f6b; continue; }
  pc = 0x473ea9; continue;
 }
 0x473ea9 => {
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.esi)), (cpu.ebx as u16)); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  if cpu.zf { pc = 0x473ebe; continue; }
  pc = 0x473eb0; continue;
 }
 0x473eb0 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.eax)), (cpu.ebx as u16)); }
  if !cpu.zf { pc = 0x473eb0; continue; }
  pc = 0x473eb7; continue;
 }
 0x473eb7 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.eax)), (cpu.ebx as u16)); }
  if !cpu.zf { pc = 0x473eb0; continue; }
  pc = 0x473ebe; continue;
 }
 0x473ebe => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x479154u32); cpu.edi = v; }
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
  let t = cpu.edi; cpu.push(0x473ed7); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { cpu.sub32(cpu.ebp, cpu.ebx); }
  if cpu.zf { pc = 0x473f0f; continue; }
  pc = 0x473edd; continue;
 }
 0x473edd => {
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x473ee3); f_0046c00f(cpu);
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x473f0f; continue; }
  pc = 0x473eec; continue;
 }
 0x473eec => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x473ef9); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x473f0b; continue; }
  pc = 0x473efd; continue;
 }
 0x473efd => {
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x473f06); f_0046c09b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x473f0b; continue;
 }
 0x473f0b => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  pc = 0x473f0f; continue;
 }
 0x473f0f => {
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x4791b4u32); cpu.push(0x473f16); cpu.call(t);
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  pc = 0x473f6d; continue;
 }
 0x473f1a => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x473f6b; continue; }
  pc = 0x473f1f; continue;
 }
 0x473f1f => {
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if !cpu.zf { pc = 0x473f2f; continue; }
  pc = 0x473f23; continue;
 }
 0x473f23 => {
  let t = cpu.r32(0x4791b8u32); cpu.push(0x473f29); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x473f6b; continue; }
  pc = 0x473f2f; continue;
 }
 0x473f2f => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edi)), (cpu.ebx as u8)); }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  if cpu.zf { pc = 0x473f3f; continue; }
  pc = 0x473f35; continue;
 }
 0x473f35 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x473f35; continue; }
  pc = 0x473f3a; continue;
 }
 0x473f3a => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x473f35; continue; }
  pc = 0x473f3f; continue;
 }
 0x473f3f => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edi); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x473f4a); f_0046c00f(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if !cpu.zf { pc = 0x473f55; continue; }
  pc = 0x473f51; continue;
 }
 0x473f51 => {
  { let v: u32 = cpu.xor32(cpu.esi, cpu.esi); cpu.esi = v; }
  pc = 0x473f60; continue;
 }
 0x473f55 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x473f5d); f_0046d8b0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  pc = 0x473f60; continue;
 }
 0x473f60 => {
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0x4791b0u32); cpu.push(0x473f67); cpu.call(t);
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x473f6d; continue;
 }
 0x473f6b => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x473f6d; continue;
 }
 0x473f6d => {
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
pub fn f_00473f74(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x473f74); }
 let mut pc: u32 = 0x473f74;
 loop { match pc {
 0x473f74 => {
  { let v: u32 = cpu.r32(0x48a62cu32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if cpu.zf { pc = 0x473f8b; continue; }
  pc = 0x473f7e; continue;
 }
 0x473f7e => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x473fac; continue; }
  pc = 0x473f82; continue;
 }
 0x473f82 => {
  { cpu.sub32(cpu.r32(0x482404u32), 0x1u32); }
  if !cpu.zf { pc = 0x473fac; continue; }
  pc = 0x473f8b; continue;
 }
 0x473f8b => {
  { let v = 0xfcu32; cpu.push(v); }
  cpu.push(0x473f95); f_00473fad(cpu);
  { let v: u32 = cpu.r32(0x48a81cu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x473fa1; continue; }
  pc = 0x473f9f; continue;
 }
 0x473f9f => {
  let t = cpu.eax; cpu.push(0x473fa1); cpu.call(t);
  pc = 0x473fa1; continue;
 }
 0x473fa1 => {
  { let v = 0xffu32; cpu.push(v); }
  cpu.push(0x473fab); f_00473fad(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x473fac; continue;
 }
 0x473fac => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00473fad(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x473fad); }
 let mut pc: u32 = 0x473fad;
 loop { match pc {
 0x473fad => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x1a4u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = 0x482e88u32; cpu.eax = v; }
  pc = 0x473fc0; continue;
 }
 0x473fc0 => {
  { cpu.sub32(cpu.edx, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x473fcf; continue; }
  pc = 0x473fc4; continue;
 }
 0x473fc4 => {
  { let v: u32 = cpu.eax.wrapping_add(0x8u32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, 0x482f18u32); }
  if (cpu.sf != cpu.of) { pc = 0x473fc0; continue; }
  pc = 0x473fcf; continue;
 }
 0x473fcf => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 3u32); cpu.esi = v; }
  { cpu.sub32(cpu.edx, cpu.r32(0x482e88u32.wrapping_add(cpu.esi))); }
  if !cpu.zf { pc = 0x4740fd; continue; }
  pc = 0x473fe1; continue;
 }
 0x473fe1 => {
  { let v: u32 = cpu.r32(0x48a62cu32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if cpu.zf { pc = 0x4740d7; continue; }
  pc = 0x473fef; continue;
 }
 0x473fef => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x474000; continue; }
  pc = 0x473ff3; continue;
 }
 0x473ff3 => {
  { cpu.sub32(cpu.r32(0x482404u32), 0x1u32); }
  if cpu.zf { pc = 0x4740d7; continue; }
  pc = 0x474000; continue;
 }
 0x474000 => {
  { cpu.sub32(cpu.edx, 0xfcu32); }
  if cpu.zf { pc = 0x4740fd; continue; }
  pc = 0x47400c; continue;
 }
 0x47400c => {
  { let v: u32 = 0xfffffe5cu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  let t = cpu.r32(0x4791acu32); cpu.push(0x474020); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x474037; continue; }
  pc = 0x474024; continue;
 }
 0x474024 => {
  { let v: u32 = 0xfffffe5cu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x47c280u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x474035); f_00474e60(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x474037; continue;
 }
 0x474037 => {
  { let v: u32 = 0xfffffe5cu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffe5cu32.wrapping_add(cpu.ebp); cpu.edi = v; }
  cpu.push(0x47404a); f_0046d830(cpu);
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, 0x3cu32); }
  if (cpu.cf || cpu.zf) { pc = 0x47407a; continue; }
  pc = 0x474051; continue;
 }
 0x474051 => {
  { let v: u32 = 0xfffffe5cu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x47405d); f_0046d830(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = 0xfffffe5cu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(0x3bu32); cpu.eax = v; }
  { let v = 0x3u32; cpu.push(v); }
  { let v: u32 = cpu.edi.wrapping_add(cpu.eax); cpu.edi = v; }
  { let v = 0x47c27cu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x474077); f_0046a170(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x47407a; continue;
 }
 0x47407a => {
  { let v: u32 = 0xffffff60u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x47c260u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x47408b); f_00474e60(cpu);
  { let v: u32 = 0xffffff60u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x474098); f_00474e70(cpu);
  { let v: u32 = 0xffffff60u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x47c25cu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4740a9); f_00474e70(cpu);
  { let v = cpu.r32(0x482e8cu32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v: u32 = 0xffffff60u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4740bb); f_00474e70(cpu);
  { let v = 0x12010u32; cpu.push(v); }
  { let v: u32 = 0xffffff60u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x47c234u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4740d1); f_00475b6f(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x4740fd; continue;
 }
 0x4740d7 => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = 0x482e8cu32.wrapping_add(cpu.esi); cpu.esi = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x4740ea); f_0046d830(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = 0xfffffff4u32; cpu.push(v); }
  let t = cpu.r32(0x479118u32); cpu.push(0x4740f6); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4790d8u32); cpu.push(0x4740fd); cpu.call(t);
  pc = 0x4740fd; continue;
 }
 0x4740fd => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00474100(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x474100); }
 let mut pc: u32 = 0x474100;
 loop { match pc {
 0x474100 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x19u32; cpu.push(v); }
  cpu.push(0x474110); f_0046eb88(cpu);
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x474118); f_004742ad(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub32(cpu.ebx, cpu.r32(0x48abccu32)); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x47412e; continue; }
  pc = 0x474127; continue;
 }
 0x474127 => {
  { let v: u32 = cpu.xor32(cpu.esi, cpu.esi); cpu.esi = v; }
  pc = 0x47429e; continue;
 }
 0x47412e => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x47428c; continue; }
  pc = 0x474136; continue;
 }
 0x474136 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = 0x482f20u32; cpu.eax = v; }
  pc = 0x47413d; continue;
 }
 0x47413d => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), cpu.ebx); }
  if cpu.zf { pc = 0x4741b5; continue; }
  pc = 0x474141; continue;
 }
 0x474141 => {
  { let v: u32 = cpu.eax.wrapping_add(0x30u32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { cpu.sub32(cpu.eax, 0x483010u32); }
  if (cpu.sf != cpu.of) { pc = 0x47413d; continue; }
  pc = 0x47414c; continue;
 }
 0x47414c => {
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x4791bcu32); cpu.push(0x474157); cpu.call(t);
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if !cpu.zf { pc = 0x474283; continue; }
  pc = 0x474162; continue;
 }
 0x474162 => {
  { let v = 0x40u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x48ade4u32) & 0x0u32; cpu.w32(0x48ade4u32, v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x48ace0u32; cpu.edi = v; }
  { cpu.sub32(cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)), cpu.esi); }
  { cpu.stos(4, true); }
  { cpu.stos(1, false); }
  { let v: u32 = cpu.ebx; cpu.w32(0x48abccu32, v); }
  if (cpu.cf || cpu.zf) { pc = 0x474270; continue; }
  pc = 0x474185; continue;
 }
 0x474185 => {
  { cpu.sub8(cpu.r8(0xffffffeeu32.wrapping_add(cpu.ebp)), 0x0u8); }
  if cpu.zf { pc = 0x47424b; continue; }
  pc = 0x47418f; continue;
 }
 0x47418f => {
  { let v: u32 = 0xffffffefu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x474192; continue;
 }
 0x474192 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x47424b; continue; }
  pc = 0x47419c; continue;
 }
 0x47419c => {
  { let v: u32 = cpu.r8(0xffffffffu32.wrapping_add(cpu.ecx)) as u32; cpu.eax = v; }
  { let v: u32 = (cpu.edx as u8) as u32; cpu.edx = v; }
  pc = 0x4741a3; continue;
 }
 0x4741a3 => {
  { cpu.sub32(cpu.eax, cpu.edx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x47423f; continue; }
  pc = 0x4741ab; continue;
 }
 0x4741ab => {
  { let v: u8 = cpu.r8(0x48ace1u32.wrapping_add(cpu.eax)) | 0x4u8; cpu.w8(0x48ace1u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x4741a3; continue;
 }
 0x4741b5 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = 0x40u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x48ace0u32; cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.edx.wrapping_mul(2)); cpu.esi = v; }
  { cpu.stos(4, true); }
  { let v: u32 = cpu.shl32(cpu.esi, 4u32); cpu.esi = v; }
  { cpu.stos(1, false); }
  { let v: u32 = 0x482f30u32.wrapping_add(cpu.esi); cpu.ebx = v; }
  pc = 0x4741d2; continue;
 }
 0x4741d2 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ebx)), 0x0u8); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  if cpu.zf { pc = 0x474205; continue; }
  pc = 0x4741d9; continue;
 }
 0x4741d9 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.ecx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x474205; continue; }
  pc = 0x4741e0; continue;
 }
 0x4741e0 => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)) as u32; cpu.eax = v; }
  { let v: u32 = (cpu.edx as u8) as u32; cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if (!cpu.cf && !cpu.zf) { pc = 0x4741fe; continue; }
  pc = 0x4741ea; continue;
 }
 0x4741ea => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x482f18u32.wrapping_add(cpu.edx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  pc = 0x4741f3; continue;
 }
 0x4741f3 => {
  { let v: u8 = cpu.r8(0x48ace1u32.wrapping_add(cpu.eax)) | (cpu.edx as u8); cpu.w8(0x48ace1u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if (cpu.cf || cpu.zf) { pc = 0x4741f3; continue; }
  pc = 0x4741fe; continue;
 }
 0x4741fe => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), 0x0u8); }
  if !cpu.zf { pc = 0x4741d9; continue; }
  pc = 0x474205; continue;
 }
 0x474205 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx.wrapping_add(0x8u32); cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x4u32); }
  if cpu.cf { pc = 0x4741d2; continue; }
  pc = 0x474211; continue;
 }
 0x474211 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x48abdcu32, v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x48abccu32, v); }
  cpu.push(0x474229); f_004742f7(cpu);
  { let v: u32 = 0x482f24u32.wrapping_add(cpu.esi); cpu.esi = v; }
  { let v: u32 = 0x48abd0u32; cpu.edi = v; }
  { cpu.movs(4, false); }
  { cpu.movs(4, false); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x48ade4u32, v); }
  { cpu.movs(4, false); }
  pc = 0x474291; continue;
 }
 0x47423f => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub8(cpu.r8(0xffffffffu32.wrapping_add(cpu.ecx)), 0x0u8); }
  if !cpu.zf { pc = 0x474192; continue; }
  pc = 0x47424b; continue;
 }
 0x47424b => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x47424d; continue;
 }
 0x47424d => {
  { let v: u8 = cpu.r8(0x48ace1u32.wrapping_add(cpu.eax)) | 0x8u8; cpu.w8(0x48ace1u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffu32); }
  if cpu.cf { pc = 0x47424d; continue; }
  pc = 0x47425c; continue;
 }
 0x47425c => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x474262); f_004742f7(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x48ade4u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0x48abdcu32, v); }
  pc = 0x474277; continue;
 }
 0x474270 => {
  { let v: u32 = cpu.r32(0x48abdcu32) & 0x0u32; cpu.w32(0x48abdcu32, v); }
  pc = 0x474277; continue;
 }
 0x474277 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x48abd0u32; cpu.edi = v; }
  { cpu.stos(4, false); }
  { cpu.stos(4, false); }
  { cpu.stos(4, false); }
  pc = 0x474291; continue;
 }
 0x474283 => {
  { cpu.sub32(cpu.r32(0x48a820u32), 0x0u32); }
  if cpu.zf { pc = 0x47429b; continue; }
  pc = 0x47428c; continue;
 }
 0x47428c => {
  cpu.push(0x474291); f_0047432a(cpu);
  pc = 0x474291; continue;
 }
 0x474291 => {
  cpu.push(0x474296); f_00474353(cpu);
  pc = 0x474127; continue;
 }
 0x47429b => {
  { let v: u32 = cpu.or32(cpu.esi, 0xffffffffu32); cpu.esi = v; }
  pc = 0x47429e; continue;
 }
 0x47429e => {
  { let v = 0x19u32; cpu.push(v); }
  cpu.push(0x4742a5); f_0046ebe9(cpu);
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
pub fn f_004742ad(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4742ad); }
 let mut pc: u32 = 0x4742ad;
 loop { match pc {
 0x4742ad => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x48a820u32) & 0x0u32; cpu.w32(0x48a820u32, v); }
  { cpu.sub32(cpu.eax, 0xfffffffeu32); }
  if !cpu.zf { pc = 0x4742cd; continue; }
  pc = 0x4742bd; continue;
 }
 0x4742bd => {
  { let v: u32 = 0x1u32; cpu.w32(0x48a820u32, v); }
  pc = cpu.r32(0x479204u32); continue;
 }
 0x4742cd => {
  { cpu.sub32(cpu.eax, 0xfffffffdu32); }
  if !cpu.zf { pc = 0x4742e2; continue; }
  pc = 0x4742d2; continue;
 }
 0x4742d2 => {
  { let v: u32 = 0x1u32; cpu.w32(0x48a820u32, v); }
  pc = cpu.r32(0x479208u32); continue;
 }
 0x4742e2 => {
  { cpu.sub32(cpu.eax, 0xfffffffcu32); }
  if !cpu.zf { pc = 0x4742f6; continue; }
  pc = 0x4742e7; continue;
 }
 0x4742e7 => {
  { let v: u32 = cpu.r32(0x48a6f0u32); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x48a820u32, v); }
  pc = 0x4742f6; continue;
 }
 0x4742f6 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004742f7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4742f7); }
 let mut pc: u32 = 0x4742f7;
 loop { match pc {
 0x4742f7 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, 0x3a4u32); cpu.eax = v; }
  if cpu.zf { pc = 0x474324; continue; }
  pc = 0x474302; continue;
 }
 0x474302 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x4u32); cpu.eax = v; }
  if cpu.zf { pc = 0x47431e; continue; }
  pc = 0x474307; continue;
 }
 0x474307 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0xdu32); cpu.eax = v; }
  if cpu.zf { pc = 0x474318; continue; }
  pc = 0x47430c; continue;
 }
 0x47430c => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x474312; continue; }
  pc = 0x47430f; continue;
 }
 0x47430f => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x474312 => {
  { let v: u32 = 0x404u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x474318 => {
  { let v: u32 = 0x412u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x47431e => {
  { let v: u32 = 0x804u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x474324 => {
  { let v: u32 = 0x411u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0047432a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x47432a); }
 let mut pc: u32 = 0x47432a;
 loop { match pc {
 0x47432a => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x40u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x48ace0u32; cpu.edi = v; }
  { cpu.stos(4, true); }
  { cpu.stos(1, false); }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = 0x48abd0u32; cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x48abccu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x48abdcu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x48ade4u32, v); }
  { cpu.stos(4, false); }
  { cpu.stos(4, false); }
  { cpu.stos(4, false); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00474353(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x474353); }
 let mut pc: u32 = 0x474353;
 loop { match pc {
 0x474353 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x514u32); cpu.esp = v; }
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x48abccu32); cpu.push(v); }
  let t = cpu.r32(0x4791bcu32); cpu.push(0x47436d); cpu.call(t);
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x47448c; continue; }
  pc = 0x474376; continue;
 }
 0x474376 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x100u32; cpu.esi = v; }
  pc = 0x47437d; continue;
 }
 0x47437d => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xfffffeecu32.wrapping_add(cpu.ebp).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.cf { pc = 0x47437d; continue; }
  pc = 0x474389; continue;
 }
 0x474389 => {
  { let v: u8 = cpu.r8(0xfffffff2u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = 0x20u8; cpu.w8(0xfffffeecu32.wrapping_add(cpu.ebp), v); }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x4743ce; continue; }
  pc = 0x474397; continue;
 }
 0x474397 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0xfffffff3u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  pc = 0x47439c; continue;
 }
 0x47439c => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.edx)) as u32; cpu.ecx = v; }
  { let v: u32 = (cpu.eax as u8) as u32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x4743c3; continue; }
  pc = 0x4743a6; continue;
 }
 0x4743a6 => {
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
  pc = 0x4743c3; continue;
 }
 0x4743c3 => {
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.edx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if !cpu.zf { pc = 0x47439c; continue; }
  pc = 0x4743cc; continue;
 }
 0x4743cc => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x4743ce; continue;
 }
 0x4743ce => {
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0xfffffaecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.r32(0x48ade4u32); cpu.push(v); }
  { let v = cpu.r32(0x48abccu32); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffeecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x4743f2); f_0047562c(cpu);
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0xfffffdecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.r32(0x48abccu32); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffeecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x48ade4u32); cpu.push(v); }
  cpu.push(0x474416); f_0046f200(cpu);
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0xfffffcecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.r32(0x48abccu32); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffeecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x200u32; cpu.push(v); }
  { let v = cpu.r32(0x48ade4u32); cpu.push(v); }
  cpu.push(0x47443e); f_0046f200(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x5cu32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0xfffffaecu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x474449; continue;
 }
 0x474449 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { cpu.and8((cpu.edx as u8), 0x1u8); }
  if cpu.zf { pc = 0x474467; continue; }
  pc = 0x474451; continue;
 }
 0x474451 => {
  { let v: u8 = cpu.r8(0x48ace1u32.wrapping_add(cpu.eax)) | 0x10u8; cpu.w8(0x48ace1u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0xfffffdecu32.wrapping_add(cpu.ebp).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  pc = 0x47445f; continue;
 }
 0x47445f => {
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x48abe0u32.wrapping_add(cpu.eax), v); }
  pc = 0x474483; continue;
 }
 0x474467 => {
  { cpu.and8((cpu.edx as u8), 0x2u8); }
  if cpu.zf { pc = 0x47447c; continue; }
  pc = 0x47446c; continue;
 }
 0x47446c => {
  { let v: u8 = cpu.r8(0x48ace1u32.wrapping_add(cpu.eax)) | 0x20u8; cpu.w8(0x48ace1u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0xfffffcecu32.wrapping_add(cpu.ebp).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  pc = 0x47445f; continue;
 }
 0x47447c => {
  { let v: u8 = cpu.r8(0x48abe0u32.wrapping_add(cpu.eax)) & 0x0u8; cpu.w8(0x48abe0u32.wrapping_add(cpu.eax), v); }
  pc = 0x474483; continue;
 }
 0x474483 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.cf { pc = 0x474449; continue; }
  pc = 0x47448a; continue;
 }
 0x47448a => {
  pc = 0x4744d5; continue;
 }
 0x47448c => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x100u32; cpu.esi = v; }
  pc = 0x474493; continue;
 }
 0x474493 => {
  { cpu.sub32(cpu.eax, 0x41u32); }
  if cpu.cf { pc = 0x4744b1; continue; }
  pc = 0x474498; continue;
 }
 0x474498 => {
  { cpu.sub32(cpu.eax, 0x5au32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x4744b1; continue; }
  pc = 0x47449d; continue;
 }
 0x47449d => {
  { let v: u8 = cpu.r8(0x48ace1u32.wrapping_add(cpu.eax)) | 0x10u8; cpu.w8(0x48ace1u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8).wrapping_add(0x20u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  pc = 0x4744a9; continue;
 }
 0x4744a9 => {
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x48abe0u32.wrapping_add(cpu.eax), v); }
  pc = 0x4744d0; continue;
 }
 0x4744b1 => {
  { cpu.sub32(cpu.eax, 0x61u32); }
  if cpu.cf { pc = 0x4744c9; continue; }
  pc = 0x4744b6; continue;
 }
 0x4744b6 => {
  { cpu.sub32(cpu.eax, 0x7au32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x4744c9; continue; }
  pc = 0x4744bb; continue;
 }
 0x4744bb => {
  { let v: u8 = cpu.r8(0x48ace1u32.wrapping_add(cpu.eax)) | 0x20u8; cpu.w8(0x48ace1u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8).wrapping_sub(0x20u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  pc = 0x4744a9; continue;
 }
 0x4744c9 => {
  { let v: u8 = cpu.r8(0x48abe0u32.wrapping_add(cpu.eax)) & 0x0u8; cpu.w8(0x48abe0u32.wrapping_add(cpu.eax), v); }
  pc = 0x4744d0; continue;
 }
 0x4744d0 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.cf { pc = 0x474493; continue; }
  pc = 0x4744d5; continue;
 }
 0x4744d5 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004744d8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4744d8); }
 let mut pc: u32 = 0x4744d8;
 loop { match pc {
 0x4744d8 => {
  { cpu.sub32(cpu.r32(0x48bf48u32), 0x0u32); }
  if !cpu.zf { pc = 0x4744f3; continue; }
  pc = 0x4744e1; continue;
 }
 0x4744e1 => {
  { let v = 0xfffffffdu32; cpu.push(v); }
  cpu.push(0x4744e8); f_00474100(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x48bf48u32, v); }
  pc = 0x4744f3; continue;
 }
 0x4744f3 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00474580(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x474580); }
 let mut pc: u32 = 0x474580;
 loop { match pc {
 0x474580 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x4745d3; continue; }
  pc = 0x47458c; continue;
 }
 0x47458c => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x8u32.wrapping_add(cpu.esp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { cpu.sub32(cpu.edx, 0x4u32); }
  if cpu.cf { pc = 0x4745c7; continue; }
  pc = 0x47459a; continue;
 }
 0x47459a => {
  { let v: u32 = cpu.neg32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  if cpu.zf { pc = 0x4745a9; continue; }
  pc = 0x4745a1; continue;
 }
 0x4745a1 => {
  { let v: u32 = cpu.edx.wrapping_sub(cpu.ecx); cpu.edx = v; }
  pc = 0x4745a3; continue;
 }
 0x4745a3 => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { pc = 0x4745a3; continue; }
  pc = 0x4745a9; continue;
 }
 0x4745a9 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 8u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.edx & 0x3u32; cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  if cpu.zf { pc = 0x4745c7; continue; }
  pc = 0x4745c1; continue;
 }
 0x4745c1 => {
  { cpu.stos(4, true); }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x4745cd; continue; }
  pc = 0x4745c7; continue;
 }
 0x4745c7 => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  if !cpu.zf { pc = 0x4745c7; continue; }
  pc = 0x4745cd; continue;
 }
 0x4745cd => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4745d3 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004745e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4745e0); }
 let mut pc: u32 = 0x4745e0;
 loop { match pc {
 0x4745e0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.edx, 0x3u32); }
  if !cpu.zf { pc = 0x47462c; continue; }
  pc = 0x4745f0; continue;
 }
 0x4745f0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { cpu.sub8((cpu.eax as u8), cpu.r8(0x0u32.wrapping_add(cpu.ecx))); }
  if !cpu.zf { pc = 0x474624; continue; }
  pc = 0x4745f6; continue;
 }
 0x4745f6 => {
  { let v: u8 = cpu.or8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x474620; continue; }
  pc = 0x4745fa; continue;
 }
 0x4745fa => {
  { cpu.sub8(((cpu.eax >> 8) as u8), cpu.r8(0x1u32.wrapping_add(cpu.ecx))); }
  if !cpu.zf { pc = 0x474624; continue; }
  pc = 0x4745ff; continue;
 }
 0x4745ff => {
  { let v: u8 = cpu.or8(((cpu.eax >> 8) as u8), ((cpu.eax >> 8) as u8)); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  if cpu.zf { pc = 0x474620; continue; }
  pc = 0x474603; continue;
 }
 0x474603 => {
  { let v: u32 = cpu.shr32(cpu.eax, 16u32); cpu.eax = v; }
  { cpu.sub8((cpu.eax as u8), cpu.r8(0x2u32.wrapping_add(cpu.ecx))); }
  if !cpu.zf { pc = 0x474624; continue; }
  pc = 0x47460b; continue;
 }
 0x47460b => {
  { let v: u8 = cpu.or8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x474620; continue; }
  pc = 0x47460f; continue;
 }
 0x47460f => {
  { cpu.sub8(((cpu.eax >> 8) as u8), cpu.r8(0x3u32.wrapping_add(cpu.ecx))); }
  if !cpu.zf { pc = 0x474624; continue; }
  pc = 0x474614; continue;
 }
 0x474614 => {
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x4u32); cpu.edx = v; }
  { let v: u8 = cpu.or8(((cpu.eax >> 8) as u8), ((cpu.eax >> 8) as u8)); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  if !cpu.zf { pc = 0x4745f0; continue; }
  pc = 0x47461e; continue;
 }
 0x47461e => {
  { let v: u32 = cpu.edi; cpu.edi = v; }
  pc = 0x474620; continue;
 }
 0x474620 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x474624 => {
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x47462c => {
  { cpu.and32(cpu.edx, 0x1u32); }
  if cpu.zf { pc = 0x474648; continue; }
  pc = 0x474634; continue;
 }
 0x474634 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { cpu.sub8((cpu.eax as u8), cpu.r8(0x0u32.wrapping_add(cpu.ecx))); }
  if !cpu.zf { pc = 0x474624; continue; }
  pc = 0x47463b; continue;
 }
 0x47463b => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u8 = cpu.or8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x474620; continue; }
  pc = 0x474640; continue;
 }
 0x474640 => {
  { cpu.and32(cpu.edx, 0x2u32); }
  if cpu.zf { pc = 0x4745f0; continue; }
  pc = 0x474648; continue;
 }
 0x474648 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.edx)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.edx.wrapping_add(0x2u32); cpu.edx = v; }
  { cpu.sub8((cpu.eax as u8), cpu.r8(0x0u32.wrapping_add(cpu.ecx))); }
  if !cpu.zf { pc = 0x474624; continue; }
  pc = 0x474652; continue;
 }
 0x474652 => {
  { let v: u8 = cpu.or8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x474620; continue; }
  pc = 0x474656; continue;
 }
 0x474656 => {
  { cpu.sub8(((cpu.eax >> 8) as u8), cpu.r8(0x1u32.wrapping_add(cpu.ecx))); }
  if !cpu.zf { pc = 0x474624; continue; }
  pc = 0x47465b; continue;
 }
 0x47465b => {
  { let v: u8 = cpu.or8(((cpu.eax >> 8) as u8), ((cpu.eax >> 8) as u8)); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  if cpu.zf { pc = 0x474620; continue; }
  pc = 0x47465f; continue;
 }
 0x47465f => {
  { let v: u32 = cpu.ecx.wrapping_add(0x2u32); cpu.ecx = v; }
  pc = 0x4745f0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00474664(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x474664); }
 let mut pc: u32 = 0x474664;
 loop { match pc {
 0x474664 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x474685); f_00475bf8(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x1cu32); cpu.esp = v; }
  { cpu.and8((cpu.ebx as u8), 0x4u8); }
  if cpu.zf { pc = 0x47469c; continue; }
  pc = 0x47468f; continue;
 }
 0x47468f => {
  { let v: u32 = 0x200u32; cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4746ca; continue;
 }
 0x47469c => {
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4746a9); f_00474c42(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and8((cpu.ebx as u8), 0x2u8); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x4746b5; continue; }
  pc = 0x4746b0; continue;
 }
 0x4746b0 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x4746ba; continue; }
  pc = 0x4746b5; continue;
 }
 0x4746b5 => {
  { let v: u32 = 0x80u32; cpu.edi = v; }
  pc = 0x4746ba; continue;
 }
 0x4746ba => {
  { cpu.and8((cpu.ebx as u8), 0x1u8); }
  if !cpu.zf { pc = 0x4746c4; continue; }
  pc = 0x4746bf; continue;
 }
 0x4746bf => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x4746ca; continue; }
  pc = 0x4746c4; continue;
 }
 0x4746c4 => {
  { let v: u32 = cpu.edi | 0x100u32; cpu.edi = v; }
  pc = 0x4746ca; continue;
 }
 0x4746ca => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.sub32(cpu.ecx, cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.ecx = v; }
  { let v = cpu.rf64(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v = cpu.st(0); cpu.wf64(0x10u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004746e3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4746e3); }
 let mut pc: u32 = 0x4746e3;
 loop { match pc {
 0x4746e3 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.r32(0x48af20u32)); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.cf { pc = 0x474764; continue; }
  pc = 0x4746f2; continue;
 }
 0x4746f2 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 5u32); cpu.eax = v; }
  { let v: u32 = 0x48ae20u32.wrapping_add(cpu.eax.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 2u32); cpu.esi = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))), 0x1u8); }
  if cpu.zf { pc = 0x474764; continue; }
  pc = 0x474712; continue;
 }
 0x474712 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x474718); f_0046ef98(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))), 0x1u8); }
  if cpu.zf { pc = 0x47474b; continue; }
  pc = 0x474722; continue;
 }
 0x474722 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x474728); f_0046ef56(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4791fcu32); cpu.push(0x474730); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x47473e; continue; }
  pc = 0x474734; continue;
 }
 0x474734 => {
  let t = cpu.r32(0x479070u32); cpu.push(0x47473a); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x474740; continue;
 }
 0x47473e => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x474740; continue;
 }
 0x474740 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x474759; continue; }
  pc = 0x474744; continue;
 }
 0x474744 => {
  cpu.push(0x474749); f_0046a48a(cpu);
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x47474b; continue;
 }
 0x47474b => {
  cpu.push(0x474750); f_0046a481(cpu);
  { let v: u32 = 0x9u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.or32(cpu.esi, 0xffffffffu32); cpu.esi = v; }
  pc = 0x474759; continue;
 }
 0x474759 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x47475f); f_0046eff7(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x474772; continue;
 }
 0x474764 => {
  cpu.push(0x474769); f_0046a481(cpu);
  { let v: u32 = 0x9u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x474772; continue;
 }
 0x474772 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00474776(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x474776); }
 let mut pc: u32 = 0x474776;
 loop { match pc {
 0x474776 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  {  }
  { let v = cpu.fpu_control; cpu.w16(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x474787); f_004747c1(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = !cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esi & cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax & cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.esi, cpu.eax); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x47479e); f_00474853(cpu);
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
pub fn f_004747ab(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4747ab); }
 let mut pc: u32 = 0x4747ab;
 loop { match pc {
 0x4747ab => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, 0xfff7ffffu32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x4747be); f_00474776(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004747c1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4747c1); }
 let mut pc: u32 = 0x4747c1;
 loop { match pc {
 0x4747c1 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { cpu.and8((cpu.ebx as u8), 0x1u8); }
  { let v = cpu.edi; cpu.push(v); }
  if cpu.zf { pc = 0x4747d2; continue; }
  pc = 0x4747cf; continue;
 }
 0x4747cf => {
  { let v = 0x10u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x4747d2; continue;
 }
 0x4747d2 => {
  { cpu.and8((cpu.ebx as u8), 0x4u8); }
  if cpu.zf { pc = 0x4747d9; continue; }
  pc = 0x4747d7; continue;
 }
 0x4747d7 => {
  { let v: u8 = (cpu.eax as u8) | 0x8u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x4747d9; continue;
 }
 0x4747d9 => {
  { cpu.and8((cpu.ebx as u8), 0x8u8); }
  if cpu.zf { pc = 0x4747e0; continue; }
  pc = 0x4747de; continue;
 }
 0x4747de => {
  { let v: u8 = (cpu.eax as u8) | 0x4u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x4747e0; continue;
 }
 0x4747e0 => {
  { cpu.and8((cpu.ebx as u8), 0x10u8); }
  if cpu.zf { pc = 0x4747e7; continue; }
  pc = 0x4747e5; continue;
 }
 0x4747e5 => {
  { let v: u8 = (cpu.eax as u8) | 0x2u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x4747e7; continue;
 }
 0x4747e7 => {
  { cpu.and8((cpu.ebx as u8), 0x20u8); }
  if cpu.zf { pc = 0x4747ee; continue; }
  pc = 0x4747ec; continue;
 }
 0x4747ec => {
  { let v: u8 = (cpu.eax as u8) | 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x4747ee; continue;
 }
 0x4747ee => {
  { cpu.and8((cpu.ebx as u8), 0x2u8); }
  if cpu.zf { pc = 0x4747f8; continue; }
  pc = 0x4747f3; continue;
 }
 0x4747f3 => {
  { let v: u32 = cpu.eax | 0x80000u32; cpu.eax = v; }
  pc = 0x4747f8; continue;
 }
 0x4747f8 => {
  { let v: u32 = (cpu.ebx as u16) as u32; cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = 0xc00u32; cpu.esi = v; }
  { let v: u32 = 0x300u32; cpu.edi = v; }
  { let v: u32 = cpu.and32(cpu.edx, cpu.esi); cpu.edx = v; }
  { let v: u32 = 0x200u32; cpu.ebp = v; }
  if cpu.zf { pc = 0x474830; continue; }
  pc = 0x474811; continue;
 }
 0x474811 => {
  { cpu.sub32(cpu.edx, 0x400u32); }
  if cpu.zf { pc = 0x47482d; continue; }
  pc = 0x474819; continue;
 }
 0x474819 => {
  { cpu.sub32(cpu.edx, 0x800u32); }
  if cpu.zf { pc = 0x474829; continue; }
  pc = 0x474821; continue;
 }
 0x474821 => {
  { cpu.sub32(cpu.edx, cpu.esi); }
  if !cpu.zf { pc = 0x474830; continue; }
  pc = 0x474825; continue;
 }
 0x474825 => {
  { let v: u32 = cpu.eax | cpu.edi; cpu.eax = v; }
  pc = 0x474830; continue;
 }
 0x474829 => {
  { let v: u32 = cpu.eax | cpu.ebp; cpu.eax = v; }
  pc = 0x474830; continue;
 }
 0x47482d => {
  { let v: u8 = ((cpu.eax >> 8) as u8) | 0x1u8; cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  pc = 0x474830; continue;
 }
 0x474830 => {
  { let v: u32 = cpu.and32(cpu.ecx, cpu.edi); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  if cpu.zf { pc = 0x474840; continue; }
  pc = 0x474835; continue;
 }
 0x474835 => {
  { cpu.sub32(cpu.ecx, cpu.ebp); }
  if !cpu.zf { pc = 0x474845; continue; }
  pc = 0x474839; continue;
 }
 0x474839 => {
  { let v: u32 = cpu.eax | 0x10000u32; cpu.eax = v; }
  pc = 0x474845; continue;
 }
 0x474840 => {
  { let v: u32 = cpu.eax | 0x20000u32; cpu.eax = v; }
  pc = 0x474845; continue;
 }
 0x474845 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { cpu.and8(((cpu.ebx >> 8) as u8), 0x10u8); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  if cpu.zf { pc = 0x474852; continue; }
  pc = 0x47484d; continue;
 }
 0x47484d => {
  { let v: u32 = cpu.or32(cpu.eax, 0x40000u32); cpu.eax = v; }
  pc = 0x474852; continue;
 }
 0x474852 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00474853(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x474853); }
 let mut pc: u32 = 0x474853;
 loop { match pc {
 0x474853 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.and8((cpu.ebx as u8), 0x10u8); }
  if cpu.zf { pc = 0x474863; continue; }
  pc = 0x474860; continue;
 }
 0x474860 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x474863; continue;
 }
 0x474863 => {
  { cpu.and8((cpu.ebx as u8), 0x8u8); }
  if cpu.zf { pc = 0x47486a; continue; }
  pc = 0x474868; continue;
 }
 0x474868 => {
  { let v: u8 = (cpu.eax as u8) | 0x4u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x47486a; continue;
 }
 0x47486a => {
  { cpu.and8((cpu.ebx as u8), 0x4u8); }
  if cpu.zf { pc = 0x474871; continue; }
  pc = 0x47486f; continue;
 }
 0x47486f => {
  { let v: u8 = (cpu.eax as u8) | 0x8u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x474871; continue;
 }
 0x474871 => {
  { cpu.and8((cpu.ebx as u8), 0x2u8); }
  if cpu.zf { pc = 0x474878; continue; }
  pc = 0x474876; continue;
 }
 0x474876 => {
  { let v: u8 = (cpu.eax as u8) | 0x10u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x474878; continue;
 }
 0x474878 => {
  { cpu.and8((cpu.ebx as u8), 0x1u8); }
  if cpu.zf { pc = 0x47487f; continue; }
  pc = 0x47487d; continue;
 }
 0x47487d => {
  { let v: u8 = (cpu.eax as u8) | 0x20u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x47487f; continue;
 }
 0x47487f => {
  { cpu.and32(cpu.ebx, 0x80000u32); }
  if cpu.zf { pc = 0x474889; continue; }
  pc = 0x474887; continue;
 }
 0x474887 => {
  { let v: u8 = (cpu.eax as u8) | 0x2u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x474889; continue;
 }
 0x474889 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = 0x300u32; cpu.edx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, cpu.edx); cpu.ecx = v; }
  { let v: u32 = 0x200u32; cpu.esi = v; }
  if cpu.zf { pc = 0x4748b6; continue; }
  pc = 0x474899; continue;
 }
 0x474899 => {
  { cpu.sub32(cpu.ecx, 0x100u32); }
  if cpu.zf { pc = 0x4748b3; continue; }
  pc = 0x4748a1; continue;
 }
 0x4748a1 => {
  { cpu.sub32(cpu.ecx, cpu.esi); }
  if cpu.zf { pc = 0x4748ae; continue; }
  pc = 0x4748a5; continue;
 }
 0x4748a5 => {
  { cpu.sub32(cpu.ecx, cpu.edx); }
  if !cpu.zf { pc = 0x4748b6; continue; }
  pc = 0x4748a9; continue;
 }
 0x4748a9 => {
  { let v: u8 = ((cpu.eax >> 8) as u8) | 0xcu8; cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  pc = 0x4748b6; continue;
 }
 0x4748ae => {
  { let v: u8 = ((cpu.eax >> 8) as u8) | 0x8u8; cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  pc = 0x4748b6; continue;
 }
 0x4748b3 => {
  { let v: u8 = ((cpu.eax >> 8) as u8) | 0x4u8; cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  pc = 0x4748b6; continue;
 }
 0x4748b6 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x30000u32); cpu.ecx = v; }
  if cpu.zf { pc = 0x4748cc; continue; }
  pc = 0x4748c0; continue;
 }
 0x4748c0 => {
  { cpu.sub32(cpu.ecx, 0x10000u32); }
  if !cpu.zf { pc = 0x4748ce; continue; }
  pc = 0x4748c8; continue;
 }
 0x4748c8 => {
  { let v: u32 = cpu.eax | cpu.esi; cpu.eax = v; }
  pc = 0x4748ce; continue;
 }
 0x4748cc => {
  { let v: u32 = cpu.eax | cpu.edx; cpu.eax = v; }
  pc = 0x4748ce; continue;
 }
 0x4748ce => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.and32(cpu.ebx, 0x40000u32); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  if cpu.zf { pc = 0x4748db; continue; }
  pc = 0x4748d8; continue;
 }
 0x4748d8 => {
  { let v: u8 = cpu.or8(((cpu.eax >> 8) as u8), 0x10u8); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  pc = 0x4748db; continue;
 }
 0x4748db => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004748dc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4748dc); }
 let mut pc: u32 = 0x4748dc;
 loop { match pc {
 0x4748dc => {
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
  if !cpu.zf { pc = 0x474921; continue; }
  pc = 0x474905; continue;
 }
 0x474905 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x3u32); }
  if (cpu.sf == cpu.of) { pc = 0x47491c; continue; }
  pc = 0x47490b; continue;
 }
 0x47490b => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.eax = v; }
  pc = 0x47490e; continue;
 }
 0x47490e => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x0u32); }
  if !cpu.zf { pc = 0x474921; continue; }
  pc = 0x474913; continue;
 }
 0x474913 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { cpu.sub32(cpu.esi, 0x3u32); }
  if (cpu.sf != cpu.of) { pc = 0x47490e; continue; }
  pc = 0x47491c; continue;
 }
 0x47491c => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x474921 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00474925(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x474925); }
 let mut pc: u32 = 0x474925;
 loop { match pc {
 0x474925 => {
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
  cpu.push(0x474955); f_00476288(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  if cpu.sf { pc = 0x474977; continue; }
  pc = 0x47495b; continue;
 }
 0x47495b => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.edi = v; }
  pc = 0x47495e; continue;
 }
 0x47495e => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x474977; continue; }
  pc = 0x474962; continue;
 }
 0x474962 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.push(v); }
  cpu.push(0x47496c); f_00476288(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(0x4u32); cpu.edi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.sf == cpu.of) { pc = 0x47495e; continue; }
  pc = 0x474977; continue;
 }
 0x474977 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0047497b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x47497b); }
 let mut pc: u32 = 0x47497b;
 loop { match pc {
 0x47497b => {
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
  if cpu.zf { pc = 0x4749df; continue; }
  pc = 0x4749be; continue;
 }
 0x4749be => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4749c8); f_004748dc(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x4749dc; continue; }
  pc = 0x4749ce; continue;
 }
 0x4749ce => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4749d7); f_00474925(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4749dc; continue;
 }
 0x4749dc => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x4749df; continue;
 }
 0x4749df => {
  { let v: u32 = cpu.edx | 0xffffffffu32; cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, (cpu.ecx & 0xff)); cpu.edx = v; }
  { let v = 0x3u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)) & cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (cpu.sf == cpu.of) { pc = 0x4749ff; continue; }
  pc = 0x4749f3; continue;
 }
 0x4749f3 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.eax); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { cpu.stos(4, true); }
  pc = 0x4749ff; continue;
 }
 0x4749ff => {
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
pub fn f_00474a07(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x474a07); }
 let mut pc: u32 = 0x474a07;
 loop { match pc {
 0x474a07 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x3u32; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  pc = 0x474a15; continue;
 }
 0x474a15 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.add32(cpu.eax, 0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  if !cpu.zf { pc = 0x474a15; continue; }
  pc = 0x474a20; continue;
 }
 0x474a20 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00474a22(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x474a22); }
 let mut pc: u32 = 0x474a22;
 loop { match pc {
 0x474a22 => {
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
pub fn f_00474a2e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x474a2e); }
 let mut pc: u32 = 0x474a2e;
 loop { match pc {
 0x474a2e => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x474a34; continue;
 }
 0x474a34 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x0u32); }
  if !cpu.zf { pc = 0x474a46; continue; }
  pc = 0x474a39; continue;
 }
 0x474a39 => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { cpu.sub32(cpu.ecx, 0x3u32); }
  if (cpu.sf != cpu.of) { pc = 0x474a34; continue; }
  pc = 0x474a42; continue;
 }
 0x474a42 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x474a46 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00474a49(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x474a49); }
 let mut pc: u32 = 0x474a49;
 loop { match pc {
 0x474a49 => {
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
  pc = 0x474a7f; continue;
 }
 0x474a7f => {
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
  if !cpu.zf { pc = 0x474a7f; continue; }
  pc = 0x474aa3; continue;
 }
 0x474aa3 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v = 0x8u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 2u32); cpu.esi = v; }
  pc = 0x474ab1; continue;
 }
 0x474ab1 => {
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if (cpu.sf != cpu.of) { pc = 0x474ac4; continue; }
  pc = 0x474ab5; continue;
 }
 0x474ab5 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(1))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(1)), v); }
  pc = 0x474acb; continue;
 }
 0x474ac4 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1))) & 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  pc = 0x474acb; continue;
 }
 0x474acb => {
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.sub32(cpu.ecx, 0x4u32); cpu.ecx = v; }
  if !cpu.sf { pc = 0x474ab1; continue; }
  pc = 0x474ad1; continue;
 }
 0x474ad1 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00474ad6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x474ad6); }
 let mut pc: u32 = 0x474ad6;
 loop { match pc {
 0x474ad6 => {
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
  if !cpu.zf { pc = 0x474b43; continue; }
  pc = 0x474b1d; continue;
 }
 0x474b1d => {
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x474b28); f_00474a2e(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x474c02; continue; }
  pc = 0x474b31; continue;
 }
 0x474b31 => {
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x474b3a); f_00474a22(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x474b3b; continue;
 }
 0x474b3b => {
  { let v = 0x2u32; cpu.push(v); }
  pc = 0x474b3d; continue;
 }
 0x474b3d => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x474c04; continue;
 }
 0x474b43 => {
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x474b50); f_00474a07(cpu);
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.push(v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x474b5c); f_0047497b(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x474b64; continue; }
  pc = 0x474b63; continue;
 }
 0x474b63 => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  pc = 0x474b64; continue;
 }
 0x474b64 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.r32(0x8u32.wrapping_add(cpu.edi))); cpu.ecx = v; }
  { cpu.sub32(cpu.ebx, cpu.ecx); }
  if (cpu.sf == cpu.of) { pc = 0x474b7c; continue; }
  pc = 0x474b70; continue;
 }
 0x474b70 => {
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x474b79); f_00474a22(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x474bb8; continue;
 }
 0x474b7c => {
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x474bbf; continue; }
  pc = 0x474b80; continue;
 }
 0x474b80 => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x474b91); f_00474a07(cpu);
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x474b9b); f_00474a49(cpu);
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.push(v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x474ba7); f_0047497b(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x474bb5); f_00474a49(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x20u32); cpu.esp = v; }
  pc = 0x474bb8; continue;
 }
 0x474bb8 => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x474b3b; continue;
 }
 0x474bbf => {
  { cpu.sub32(cpu.ebx, cpu.r32(0x0u32.wrapping_add(cpu.edi))); }
  if (cpu.sf != cpu.of) { pc = 0x474beb; continue; }
  pc = 0x474bc3; continue;
 }
 0x474bc3 => {
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x474bcc); f_00474a22(cpu);
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.push(v); }
  { let v: u8 = cpu.r8(0xfffffff7u32.wrapping_add(cpu.ebp)) | 0x80u8; cpu.w8(0xfffffff7u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x474bdc); f_00474a49(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.edi))); cpu.esi = v; }
  { let v = 0x1u32; cpu.push(v); }
  pc = 0x474b3d; continue;
 }
 0x474beb => {
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u8 = cpu.r8(0xfffffff7u32.wrapping_add(cpu.ebp)) & 0x7fu8; cpu.w8(0xfffffff7u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi.wrapping_add(cpu.ebx); cpu.esi = v; }
  cpu.push(0x474c00); f_00474a49(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x474c02; continue;
 }
 0x474c02 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x474c04; continue;
 }
 0x474c04 => {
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
  if !cpu.zf { pc = 0x474c33; continue; }
  pc = 0x474c26; continue;
 }
 0x474c26 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x474c3d; continue;
 }
 0x474c33 => {
  { cpu.sub32(cpu.edi, 0x20u32); }
  if !cpu.zf { pc = 0x474c3d; continue; }
  pc = 0x474c38; continue;
 }
 0x474c38 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x474c3d; continue;
 }
 0x474c3d => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00474c42(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x474c42); }
 let mut pc: u32 = 0x474c42;
 loop { match pc {
 0x474c42 => {
  { let v = 0x483018u32; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x474c54); f_00474ad6(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00474c58(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x474c58); }
 let mut pc: u32 = 0x474c58;
 loop { match pc {
 0x474c58 => {
  { let v = 0x483030u32; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x474c6a); f_00474ad6(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00474c6e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x474c6e); }
 let mut pc: u32 = 0x474c6e;
 loop { match pc {
 0x474c6e => {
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
  cpu.push(0x474c8a); f_00475bf8(cpu);
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x474c96); f_00474c42(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x24u32); cpu.esp = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00474c9b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x474c9b); }
 let mut pc: u32 = 0x474c9b;
 loop { match pc {
 0x474c9b => {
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
  cpu.push(0x474cb7); f_00475bf8(cpu);
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x474cc3); f_00474c58(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x24u32); cpu.esp = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00474cc8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x474cc8); }
 let mut pc: u32 = 0x474cc8;
 loop { match pc {
 0x474cc8 => {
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
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x474d05; continue; }
  pc = 0x474ce6; continue;
 }
 0x474ce6 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x474ceb; continue;
 }
 0x474ceb => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x474cf7; continue; }
  pc = 0x474cf1; continue;
 }
 0x474cf1 => {
  { let v: u32 = (cpu.edx as u8) as i8 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  pc = 0x474cfa; continue;
 }
 0x474cf7 => {
  { let v = 0x30u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  pc = 0x474cfa; continue;
 }
 0x474cfa => {
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0x8u32.wrapping_add(cpu.ebp))); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x474ceb; continue; }
  pc = 0x474d02; continue;
 }
 0x474d02 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  pc = 0x474d05; continue;
 }
 0x474d05 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) & 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if (cpu.sf != cpu.of) { pc = 0x474d1e; continue; }
  pc = 0x474d0c; continue;
 }
 0x474d0c => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), 0x35u8); }
  if (cpu.sf != cpu.of) { pc = 0x474d1e; continue; }
  pc = 0x474d11; continue;
 }
 0x474d11 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x39u8); }
  if !cpu.zf { pc = 0x474d1c; continue; }
  pc = 0x474d17; continue;
 }
 0x474d17 => {
  { let v: u8 = 0x30u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x474d11; continue;
 }
 0x474d1c => {
  { let v: u8 = cpu.inc8(cpu.r8(0x0u32.wrapping_add(cpu.eax))); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x474d1e; continue;
 }
 0x474d1e => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.esi)), 0x31u8); }
  if !cpu.zf { pc = 0x474d28; continue; }
  pc = 0x474d23; continue;
 }
 0x474d23 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x4u32.wrapping_add(cpu.edx))); cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  pc = 0x474d3a; continue;
 }
 0x474d28 => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x474d2e); f_0046d830(cpu);
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x474d37); f_0046b170(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  pc = 0x474d3a; continue;
 }
 0x474d3a => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00474d3f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x474d3f); }
 let mut pc: u32 = 0x474d3f;
 loop { match pc {
 0x474d3f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x28u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x474d54); f_00474d9b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = 0xffffffd8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.esi = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x11u32; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.edi = v; }
  { cpu.movs(4, false); }
  { cpu.movs(4, false); }
  { cpu.movs(2, false); }
  cpu.push(0x474d6f); f_00476429(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r8(0xffffffdau32.wrapping_add(cpu.ebp)) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r16(0xffffffd8u32.wrapping_add(cpu.ebp)) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0xffffffdcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x474d8f); f_00474e60(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00474d9b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x474d9b); }
 let mut pc: u32 = 0x474d9b;
 loop { match pc {
 0x474d9b => {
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
  if cpu.zf { pc = 0x474de9; continue; }
  pc = 0x474dd6; continue;
 }
 0x474dd6 => {
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if cpu.zf { pc = 0x474de2; continue; }
  pc = 0x474dda; continue;
 }
 0x474dda => {
  { let v: u32 = 0x3c00u32.wrapping_add(cpu.ecx); cpu.edi = v; }
  pc = 0x474e0a; continue;
 }
 0x474de2 => {
  { let v: u32 = 0x7fffu32; cpu.edi = v; }
  pc = 0x474e0a; continue;
 }
 0x474de9 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if !cpu.zf { pc = 0x474e01; continue; }
  pc = 0x474def; continue;
 }
 0x474def => {
  { cpu.sub32(cpu.edx, cpu.ebx); }
  if !cpu.zf { pc = 0x474e01; continue; }
  pc = 0x474df3; continue;
 }
 0x474df3 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x8u32.wrapping_add(cpu.eax), v); }
  pc = 0x474e4c; continue;
 }
 0x474e01 => {
  { let v: u32 = 0x3c01u32.wrapping_add(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x474e0a; continue;
 }
 0x474e0a => {
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 21u32); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 11u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx | cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx | cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 11u32); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x474e22; continue;
 }
 0x474e22 => {
  { cpu.and32(cpu.esi, cpu.ecx); }
  if !cpu.zf { pc = 0x474e43; continue; }
  pc = 0x474e26; continue;
 }
 0x474e26 => {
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
  pc = 0x474e22; continue;
 }
 0x474e43 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.or32(cpu.ecx, cpu.edi); cpu.ecx = v; }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0x8u32.wrapping_add(cpu.eax), v); }
  pc = 0x474e4c; continue;
 }
 0x474e4c => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00474e60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x474e60); }
 let mut pc: u32 = 0x474e60;
 loop { match pc {
 0x474e60 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  pc = 0x474ed1; continue;
 }
 0x474ed1 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, 0x3u32); }
  if cpu.zf { pc = 0x474ef6; continue; }
  pc = 0x474edd; continue;
 }
 0x474edd => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x474f48; continue; }
  pc = 0x474ee4; continue;
 }
 0x474ee4 => {
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.and32(cpu.ecx, 0x3u32); }
  if !cpu.zf { pc = 0x474edd; continue; }
  pc = 0x474eef; continue;
 }
 0x474eef => {
  pc = 0x474ef6; continue;
 }
 0x474ef1 => {
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  pc = 0x474ef6; continue;
 }
 0x474ef6 => {
  { let v: u32 = 0x7efefeffu32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax ^ cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  { cpu.and32(cpu.eax, 0x81010100u32); }
  if cpu.zf { pc = 0x474ef1; continue; }
  pc = 0x474f10; continue;
 }
 0x474f10 => {
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x474f48; continue; }
  pc = 0x474f14; continue;
 }
 0x474f14 => {
  { cpu.and8(((cpu.edx >> 8) as u8), ((cpu.edx >> 8) as u8)); }
  if cpu.zf { pc = 0x474f3f; continue; }
  pc = 0x474f18; continue;
 }
 0x474f18 => {
  { cpu.and32(cpu.edx, 0xff0000u32); }
  if cpu.zf { pc = 0x474f32; continue; }
  pc = 0x474f20; continue;
 }
 0x474f20 => {
  { cpu.and32(cpu.edx, 0xff000000u32); }
  if cpu.zf { pc = 0x474f2a; continue; }
  pc = 0x474f28; continue;
 }
 0x474f28 => {
  pc = 0x474ef1; continue;
 }
 0x474f2a => {
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x474f32 => {
  { let v: u16 = (cpu.edx as u16); cpu.w16(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x474f3f => {
  { let v: u16 = (cpu.edx as u16); cpu.w16(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x474f48 => {
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00474e70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x474e70); }
 let mut pc: u32 = 0x474e70;
 loop { match pc {
 0x474e70 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.and32(cpu.ecx, 0x3u32); }
  if cpu.zf { pc = 0x474e8c; continue; }
  pc = 0x474e7d; continue;
 }
 0x474e7d => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x474ebf; continue; }
  pc = 0x474e84; continue;
 }
 0x474e84 => {
  { cpu.and32(cpu.ecx, 0x3u32); }
  if !cpu.zf { pc = 0x474e7d; continue; }
  pc = 0x474e8c; continue;
 }
 0x474e8c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = 0x7efefeffu32; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax ^ cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  { cpu.and32(cpu.eax, 0x81010100u32); }
  if cpu.zf { pc = 0x474e8c; continue; }
  pc = 0x474ea4; continue;
 }
 0x474ea4 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x474ece; continue; }
  pc = 0x474eab; continue;
 }
 0x474eab => {
  { cpu.and8(((cpu.eax >> 8) as u8), ((cpu.eax >> 8) as u8)); }
  if cpu.zf { pc = 0x474ec9; continue; }
  pc = 0x474eaf; continue;
 }
 0x474eaf => {
  { cpu.and32(cpu.eax, 0xff0000u32); }
  if cpu.zf { pc = 0x474ec4; continue; }
  pc = 0x474eb6; continue;
 }
 0x474eb6 => {
  { cpu.and32(cpu.eax, 0xff000000u32); }
  if cpu.zf { pc = 0x474ebf; continue; }
  pc = 0x474ebd; continue;
 }
 0x474ebd => {
  pc = 0x474e8c; continue;
 }
 0x474ebf => {
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.ecx); cpu.edi = v; }
  pc = 0x474ed1; continue;
 }
 0x474ec4 => {
  { let v: u32 = 0xfffffffeu32.wrapping_add(cpu.ecx); cpu.edi = v; }
  pc = 0x474ed1; continue;
 }
 0x474ec9 => {
  { let v: u32 = 0xfffffffdu32.wrapping_add(cpu.ecx); cpu.edi = v; }
  pc = 0x474ed1; continue;
 }
 0x474ece => {
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ecx); cpu.edi = v; }
  pc = 0x474ed1; continue;
 }
 0x474ed1 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, 0x3u32); }
  if cpu.zf { pc = 0x474ef6; continue; }
  pc = 0x474edd; continue;
 }
 0x474edd => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x474f48; continue; }
  pc = 0x474ee4; continue;
 }
 0x474ee4 => {
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.and32(cpu.ecx, 0x3u32); }
  if !cpu.zf { pc = 0x474edd; continue; }
  pc = 0x474eef; continue;
 }
 0x474eef => {
  pc = 0x474ef6; continue;
 }
 0x474ef1 => {
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  pc = 0x474ef6; continue;
 }
 0x474ef6 => {
  { let v: u32 = 0x7efefeffu32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax ^ cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  { cpu.and32(cpu.eax, 0x81010100u32); }
  if cpu.zf { pc = 0x474ef1; continue; }
  pc = 0x474f10; continue;
 }
 0x474f10 => {
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x474f48; continue; }
  pc = 0x474f14; continue;
 }
 0x474f14 => {
  { cpu.and8(((cpu.edx >> 8) as u8), ((cpu.edx >> 8) as u8)); }
  if cpu.zf { pc = 0x474f3f; continue; }
  pc = 0x474f18; continue;
 }
 0x474f18 => {
  { cpu.and32(cpu.edx, 0xff0000u32); }
  if cpu.zf { pc = 0x474f32; continue; }
  pc = 0x474f20; continue;
 }
 0x474f20 => {
  { cpu.and32(cpu.edx, 0xff000000u32); }
  if cpu.zf { pc = 0x474f2a; continue; }
  pc = 0x474f28; continue;
 }
 0x474f28 => {
  pc = 0x474ef1; continue;
 }
 0x474f2a => {
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x474f32 => {
  { let v: u16 = (cpu.edx as u16); cpu.w16(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x474f3f => {
  { let v: u16 = (cpu.edx as u16); cpu.w16(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x474f48 => {
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00474f50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x474f50); }
 let mut pc: u32 = 0x474f50;
 loop { match pc {
 0x474f50 => {
  { let v = 0x2u32; cpu.push(v); }
  cpu.push(0x474f57); f_0046c568(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00474fb6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x474fb6); }
 let mut pc: u32 = 0x474fb6;
 loop { match pc {
 0x474fb6 => {
  { let v = 0x474f70u32; cpu.push(v); }
  let t = cpu.r32(0x47920cu32); cpu.push(0x474fc1); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x48a82cu32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00474fc7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x474fc7); }
 let mut pc: u32 = 0x474fc7;
 loop { match pc {
 0x474fc7 => {
  { let v = cpu.r32(0x48a82cu32); cpu.push(v); }
  let t = cpu.r32(0x47920cu32); cpu.push(0x474fd3); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00474fd4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x474fd4); }
 let mut pc: u32 = 0x474fd4;
 loop { match pc {
 0x474fd4 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  let t = cpu.r32(0x479200u32); cpu.push(0x474fe6); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x474fec; continue; }
  pc = 0x474fea; continue;
 }
 0x474fea => {
  { let v: u32 = cpu.xor32(cpu.esi, cpu.esi); cpu.esi = v; }
  pc = 0x474fec; continue;
 }
 0x474fec => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00474ff0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x474ff0); }
 let mut pc: u32 = 0x474ff0;
 loop { match pc {
 0x474ff0 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  let t = cpu.r32(0x4791a4u32); cpu.push(0x475002); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x475008; continue; }
  pc = 0x475006; continue;
 }
 0x475006 => {
  { let v: u32 = cpu.xor32(cpu.esi, cpu.esi); cpu.esi = v; }
  pc = 0x475008; continue;
 }
 0x475008 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0047500c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x47500c); }
 let mut pc: u32 = 0x47500c;
 loop { match pc {
 0x47500c => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.push(v); }
  let t = cpu.r32(0x4791f8u32); cpu.push(0x47501a); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x475020; continue; }
  pc = 0x47501e; continue;
 }
 0x47501e => {
  { let v: u32 = cpu.xor32(cpu.esi, cpu.esi); cpu.esi = v; }
  pc = 0x475020; continue;
 }
 0x475020 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0047506a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x47506a); }
 let mut pc: u32 = 0x47506a;
 loop { match pc {
 0x47506a => {
  { cpu.sub32(cpu.r32(0x48a950u32), 0x0u32); }
  if !cpu.zf { pc = 0x475097; continue; }
  pc = 0x475073; continue;
 }
 0x475073 => {
  { let v = 0xbu32; cpu.push(v); }
  cpu.push(0x47507a); f_0046eb88(cpu);
  { cpu.sub32(cpu.r32(0x48a950u32), 0x0u32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x47508f; continue; }
  pc = 0x475084; continue;
 }
 0x475084 => {
  cpu.push(0x475089); f_00475098(cpu);
  { let v: u32 = cpu.inc32(cpu.r32(0x48a950u32)); cpu.w32(0x48a950u32, v); }
  pc = 0x47508f; continue;
 }
 0x47508f => {
  { let v = 0xbu32; cpu.push(v); }
  cpu.push(0x475096); f_0046ebe9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x475097; continue;
 }
 0x475097 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00475098(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x475098); }
 let mut pc: u32 = 0x475098;
 loop { match pc {
 0x475098 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0xcu32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x4750ae); f_0046eb88(cpu);
  { let v: u32 = cpu.r32(0x4830f8u32) | 0xffffffffu32; cpu.w32(0x4830f8u32, v); }
  { let v: u32 = cpu.r32(0x4830e8u32) | 0xffffffffu32; cpu.w32(0x4830e8u32, v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x48a898u32, v); }
  { let v: u32 = 0x47c2d8u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x4750ce); f_004766bc(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if !cpu.zf { pc = 0x4751d6; continue; }
  pc = 0x4750d9; continue;
 }
 0x4750d9 => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x4750df); f_0046ebe9(cpu);
  { let v: u32 = 0x48a8a0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  let t = cpu.r32(0x4790fcu32); cpu.push(0x4750ec); cpu.call(t);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x47531a; continue; }
  pc = 0x4750f5; continue;
 }
 0x4750f5 => {
  { let v: u32 = cpu.r32(0x48a8a0u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x48a8f4u32); cpu.ecx = v; }
  { let v: u32 = cpu.imul2_32(cpu.eax, 0x3cu32); cpu.eax = v; }
  { cpu.sub16(cpu.r16(0x48a8e6u32), (cpu.ebx as u16)); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x483050u32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x48a898u32, v); }
  if cpu.zf { pc = 0x475126; continue; }
  pc = 0x47511a; continue;
 }
 0x47511a => {
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.imul2_32(cpu.esi, 0x3cu32); cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x483050u32, v); }
  pc = 0x475126; continue;
 }
 0x475126 => {
  { cpu.sub16(cpu.r16(0x48a93au32), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x47514a; continue; }
  pc = 0x47512f; continue;
 }
 0x47512f => {
  { let v: u32 = cpu.r32(0x48a948u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x47514a; continue; }
  pc = 0x475138; continue;
 }
 0x475138 => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x483054u32, v); }
  { let v: u32 = cpu.imul2_32(cpu.eax, 0x3cu32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x483058u32, v); }
  pc = 0x475156; continue;
 }
 0x47514a => {
  { let v: u32 = cpu.ebx; cpu.w32(0x483054u32, v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x483058u32, v); }
  pc = 0x475156; continue;
 }
 0x475156 => {
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x479154u32); cpu.esi = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x3fu32; cpu.push(v); }
  { let v: u32 = 0x220u32; cpu.edi = v; }
  { let v = cpu.r32(0x4830dcu32); cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x48a8a4u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x48a6f0u32); cpu.push(v); }
  let t = cpu.esi; cpu.push(0x47517e); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x475192; continue; }
  pc = 0x475182; continue;
 }
 0x475182 => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), cpu.ebx); }
  if !cpu.zf { pc = 0x475192; continue; }
  pc = 0x475187; continue;
 }
 0x475187 => {
  { let v: u32 = cpu.r32(0x4830dcu32); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x3fu32.wrapping_add(cpu.eax)) & 0x0u8; cpu.w8(0x3fu32.wrapping_add(cpu.eax), v); }
  pc = 0x47519a; continue;
 }
 0x475192 => {
  { let v: u32 = cpu.r32(0x4830dcu32); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) & 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x47519a; continue;
 }
 0x47519a => {
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x3fu32; cpu.push(v); }
  { let v = cpu.r32(0x4830e0u32); cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x48a8f8u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x48a6f0u32); cpu.push(v); }
  let t = cpu.esi; cpu.push(0x4751b7); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x475309; continue; }
  pc = 0x4751bf; continue;
 }
 0x4751bf => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), cpu.ebx); }
  if !cpu.zf { pc = 0x475309; continue; }
  pc = 0x4751c8; continue;
 }
 0x4751c8 => {
  { let v: u32 = cpu.r32(0x4830e0u32); cpu.eax = v; }
  { let v: u8 = cpu.and8(cpu.r8(0x3fu32.wrapping_add(cpu.eax)), 0x0u8); cpu.w8(0x3fu32.wrapping_add(cpu.eax), v); }
  pc = 0x47531a; continue;
 }
 0x4751d6 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.esi)), 0x0u8); }
  if cpu.zf { pc = 0x475313; continue; }
  pc = 0x4751df; continue;
 }
 0x4751df => {
  { let v: u32 = cpu.r32(0x48a94cu32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x4751f9; continue; }
  pc = 0x4751e8; continue;
 }
 0x4751e8 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4751ef); f_004745e0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x475313; continue; }
  pc = 0x4751f9; continue;
 }
 0x4751f9 => {
  { let v = cpu.r32(0x48a94cu32); cpu.push(v); }
  cpu.push(0x475204); f_0046c09b(cpu);
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x47520a); f_0046d830(cpu);
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x475211); f_0046c00f(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = cpu.eax; cpu.w32(0x48a94cu32, v); }
  if cpu.zf { pc = 0x475313; continue; }
  pc = 0x475221; continue;
 }
 0x475221 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x475228); f_00474e60(cpu);
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x47522e); f_0046ebe9(cpu);
  { let v = 0x3u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x4830dcu32); cpu.push(v); }
  cpu.push(0x47523c); f_0046a170(cpu);
  { let v: u32 = cpu.r32(0x4830dcu32); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x3u32); cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x18u32); cpu.esp = v; }
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.eax)) & 0x0u8; cpu.w8(0x3u32.wrapping_add(cpu.eax), v); }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.esi)), 0x2du8); }
  if !cpu.zf { pc = 0x475258; continue; }
  pc = 0x475250; continue;
 }
 0x475250 => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x475258; continue;
 }
 0x475258 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x47525e); f_0046c348(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u8 = 0x30u8; cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.imul2_32(cpu.ecx, 0xe10u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x483050u32, v); }
  pc = 0x47526f; continue;
 }
 0x47526f => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0x2bu8); }
  if cpu.zf { pc = 0x47527d; continue; }
  pc = 0x475275; continue;
 }
 0x475275 => {
  { cpu.sub8((cpu.eax as u8), (cpu.ebx as u8)); }
  if (cpu.sf != cpu.of) { pc = 0x475280; continue; }
  pc = 0x475279; continue;
 }
 0x475279 => {
  { cpu.sub8((cpu.eax as u8), 0x39u8); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x475280; continue; }
  pc = 0x47527d; continue;
 }
 0x47527d => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x47526f; continue;
 }
 0x475280 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.esi)), 0x3au8); }
  if !cpu.zf { pc = 0x4752d3; continue; }
  pc = 0x475285; continue;
 }
 0x475285 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x47528c); f_0046c348(cpu);
  { let v: u32 = cpu.imul2_32(cpu.eax, 0x3cu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x483050u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x483050u32, v); }
  pc = 0x47529e; continue;
 }
 0x47529e => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), (cpu.ebx as u8)); }
  if (cpu.sf != cpu.of) { pc = 0x4752ab; continue; }
  pc = 0x4752a4; continue;
 }
 0x4752a4 => {
  { cpu.sub8((cpu.eax as u8), 0x39u8); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4752ab; continue; }
  pc = 0x4752a8; continue;
 }
 0x4752a8 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x47529e; continue;
 }
 0x4752ab => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.esi)), 0x3au8); }
  if !cpu.zf { pc = 0x4752d3; continue; }
  pc = 0x4752b0; continue;
 }
 0x4752b0 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4752b7); f_0046c348(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x483050u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x483050u32, v); }
  pc = 0x4752c6; continue;
 }
 0x4752c6 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), (cpu.ebx as u8)); }
  if (cpu.sf != cpu.of) { pc = 0x4752d3; continue; }
  pc = 0x4752cc; continue;
 }
 0x4752cc => {
  { cpu.sub8((cpu.eax as u8), 0x39u8); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4752d3; continue; }
  pc = 0x4752d0; continue;
 }
 0x4752d0 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x4752c6; continue;
 }
 0x4752d3 => {
  { cpu.sub32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x4752e1; continue; }
  pc = 0x4752d9; continue;
 }
 0x4752d9 => {
  { let v: u32 = cpu.neg32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x483050u32, v); }
  pc = 0x4752e1; continue;
 }
 0x4752e1 => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) as i8 as i32 as u32; cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.eax; cpu.w32(0x483054u32, v); }
  if cpu.zf { pc = 0x475309; continue; }
  pc = 0x4752ed; continue;
 }
 0x4752ed => {
  { let v = 0x3u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x4830e0u32); cpu.push(v); }
  cpu.push(0x4752fb); f_0046a170(cpu);
  { let v: u32 = cpu.r32(0x4830e0u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u8 = cpu.and8(cpu.r8(0x3u32.wrapping_add(cpu.eax)), 0x0u8); cpu.w8(0x3u32.wrapping_add(cpu.eax), v); }
  pc = 0x47531a; continue;
 }
 0x475309 => {
  { let v: u32 = cpu.r32(0x4830e0u32); cpu.eax = v; }
  { let v: u8 = cpu.and8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x47531a; continue;
 }
 0x475313 => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x475319); f_0046ebe9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x47531a; continue;
 }
 0x47531a => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0047531f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x47531f); }
 let mut pc: u32 = 0x47531f;
 loop { match pc {
 0x47531f => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0xbu32; cpu.push(v); }
  cpu.push(0x475327); f_0046eb88(cpu);
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x475330); f_00475340(cpu);
  { let v = 0xbu32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  cpu.push(0x475339); f_0046ebe9(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00475340(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x475340); }
 let mut pc: u32 = 0x475340;
 loop { match pc {
 0x475340 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.r32(0x483054u32), cpu.edi); }
  if !cpu.zf { pc = 0x475354; continue; }
  pc = 0x47534d; continue;
 }
 0x47534d => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x4754a0; continue;
 }
 0x475354 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x4830e8u32)); }
  if !cpu.zf { pc = 0x475372; continue; }
  pc = 0x475366; continue;
 }
 0x475366 => {
  { cpu.sub32(cpu.eax, cpu.r32(0x4830f8u32)); }
  if cpu.zf { pc = 0x475474; continue; }
  pc = 0x475372; continue;
 }
 0x475372 => {
  { cpu.sub32(cpu.r32(0x48a898u32), cpu.edi); }
  if cpu.zf { pc = 0x47544a; continue; }
  pc = 0x47537e; continue;
 }
 0x47537e => {
  { let v: u32 = cpu.r16(0x48a946u32) as u32; cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { cpu.sub16(cpu.r16(0x48a938u32), (cpu.edi as u16)); }
  { let v: u32 = cpu.r16(0x48a944u32) as u32; cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r16(0x48a942u32) as u32; cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r16(0x48a940u32) as u32; cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  if !cpu.zf { pc = 0x4753c4; continue; }
  pc = 0x4753a7; continue;
 }
 0x4753a7 => {
  { let v: u32 = cpu.r16(0x48a93cu32) as u32; cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r16(0x48a93eu32) as u32; cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r16(0x48a93au32) as u32; cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  pc = 0x4753d8; continue;
 }
 0x4753c4 => {
  { let v: u32 = cpu.r16(0x48a93eu32) as u32; cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r16(0x48a93au32) as u32; cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  pc = 0x4753d8; continue;
 }
 0x4753d8 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4753de); f_004754ec(cpu);
  { let v: u32 = cpu.r16(0x48a8f2u32) as u32; cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x2cu32); cpu.esp = v; }
  { cpu.sub16(cpu.r16(0x48a8e4u32), (cpu.edi as u16)); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r16(0x48a8f0u32) as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r16(0x48a8eeu32) as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r16(0x48a8ecu32) as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  if !cpu.zf { pc = 0x475432; continue; }
  pc = 0x47540a; continue;
 }
 0x47540a => {
  { let v: u32 = cpu.r16(0x48a8e8u32) as u32; cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r16(0x48a8eau32) as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r16(0x48a8e6u32) as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  pc = 0x475427; continue;
 }
 0x475427 => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x47542d); f_004754ec(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x2cu32); cpu.esp = v; }
  pc = 0x475474; continue;
 }
 0x475432 => {
  { let v: u32 = cpu.r16(0x48a8eau32) as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r16(0x48a8e6u32) as u32; cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  pc = 0x475427; continue;
 }
 0x47544a => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x47545c); f_004754ec(cpu);
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x5u32; cpu.push(v); }
  { let v = 0xau32; cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x475471); f_004754ec(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x58u32); cpu.esp = v; }
  pc = 0x475474; continue;
 }
 0x475474 => {
  { let v: u32 = cpu.r32(0x4830ecu32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4830fcu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x4754a4; continue; }
  pc = 0x475486; continue;
 }
 0x475486 => {
  { cpu.sub32(cpu.ecx, cpu.edx); }
  if (cpu.sf != cpu.of) { pc = 0x47534d; continue; }
  pc = 0x47548e; continue;
 }
 0x47548e => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x47534d; continue; }
  pc = 0x475496; continue;
 }
 0x475496 => {
  { cpu.sub32(cpu.ecx, cpu.edx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4754b8; continue; }
  pc = 0x47549a; continue;
 }
 0x47549a => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x4754b8; continue; }
  pc = 0x47549e; continue;
 }
 0x47549e => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  pc = 0x4754a0; continue;
 }
 0x4754a0 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4754a4 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x47549e; continue; }
  pc = 0x4754a8; continue;
 }
 0x4754a8 => {
  { cpu.sub32(cpu.ecx, cpu.edx); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x47549e; continue; }
  pc = 0x4754ac; continue;
 }
 0x4754ac => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4754b8; continue; }
  pc = 0x4754b0; continue;
 }
 0x4754b0 => {
  { cpu.sub32(cpu.ecx, cpu.edx); }
  if (cpu.sf != cpu.of) { pc = 0x47534d; continue; }
  pc = 0x4754b8; continue;
 }
 0x4754b8 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.imul2_32(cpu.eax, 0x3cu32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x4u32.wrapping_add(cpu.esi))); cpu.eax = v; }
  { let v: u32 = cpu.imul2_32(cpu.eax, 0x3cu32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.esi))); cpu.eax = v; }
  { let v: u32 = cpu.imul2_32(cpu.eax, 0x3e8u32); cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.edx); }
  if !cpu.zf { pc = 0x4754df; continue; }
  pc = 0x4754d0; continue;
 }
 0x4754d0 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x4830f0u32)); }
  { let v: u8 = ((cpu.sf == cpu.of)) as u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  pc = 0x4754db; continue;
 }
 0x4754db => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  pc = 0x4754a0; continue;
 }
 0x4754df => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x483100u32)); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  pc = 0x4754db; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004754ec(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4754ec); }
 let mut pc: u32 = 0x4754ec;
 loop { match pc {
 0x4754ec => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0x1u32); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  if !cpu.zf { pc = 0x475587; continue; }
  pc = 0x4754fe; continue;
 }
 0x4754fe => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.and32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), 0x3u32); cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  if !cpu.zf { pc = 0x475517; continue; }
  pc = 0x47550c; continue;
 }
 0x47550c => {
  { let v: u32 = cpu.shl32(cpu.esi, 2u32); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x483100u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  pc = 0x475520; continue;
 }
 0x475517 => {
  { let v: u32 = cpu.shl32(cpu.esi, 2u32); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x483134u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  pc = 0x475520; continue;
 }
 0x475520 => {
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.imul2_32(cpu.edx, 0x16du32); cpu.edx = v; }
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.sar32(cpu.eax, 2u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v = 0x7u32; cpu.push(v); }
  { let v: u32 = cpu.edi.wrapping_add(cpu.eax); cpu.edi = v; }
  { let v: u32 = 0xffff9c25u32.wrapping_add(cpu.edx).wrapping_add(cpu.edi.wrapping_mul(1)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.edi; cpu.idiv32(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.sub32(cpu.edx, cpu.r32(0x1cu32.wrapping_add(cpu.ebp))); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x47555a; continue; }
  pc = 0x47554c; continue;
 }
 0x47554c => {
  { let v: u32 = cpu.imul2_32(cpu.eax, 0x7u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x1cu32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { let v: u32 = 0xfffffff9u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  pc = 0x475564; continue;
 }
 0x47555a => {
  { let v: u32 = cpu.imul2_32(cpu.eax, 0x7u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x1cu32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  pc = 0x475564; continue;
 }
 0x475564 => {
  { cpu.sub32(cpu.r32(0x18u32.wrapping_add(cpu.ebp)), 0x5u32); }
  if !cpu.zf { pc = 0x4755a2; continue; }
  pc = 0x47556a; continue;
 }
 0x47556a => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x475578; continue; }
  pc = 0x475570; continue;
 }
 0x475570 => {
  { let v: u32 = cpu.r32(0x483104u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  pc = 0x47557e; continue;
 }
 0x475578 => {
  { let v: u32 = cpu.r32(0x483138u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  pc = 0x47557e; continue;
 }
 0x47557e => {
  { cpu.sub32(cpu.ecx, cpu.esi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4755a2; continue; }
  pc = 0x475582; continue;
 }
 0x475582 => {
  { let v: u32 = cpu.ecx.wrapping_sub(0x7u32); cpu.ecx = v; }
  pc = 0x4755a2; continue;
 }
 0x475587 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and8((cpu.ebx as u8), 0x3u8); }
  if !cpu.zf { pc = 0x475598; continue; }
  pc = 0x47558f; continue;
 }
 0x47558f => {
  { let v: u32 = cpu.r32(0x483100u32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.ecx = v; }
  pc = 0x47559f; continue;
 }
 0x475598 => {
  { let v: u32 = cpu.r32(0x483134u32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.ecx = v; }
  pc = 0x47559f; continue;
 }
 0x47559f => {
  { let v: u32 = cpu.ecx.wrapping_add(cpu.r32(0x20u32.wrapping_add(cpu.ebp))); cpu.ecx = v; }
  pc = 0x4755a2; continue;
 }
 0x4755a2 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0x1u32); }
  if !cpu.zf { pc = 0x4755d3; continue; }
  pc = 0x4755a8; continue;
 }
 0x4755a8 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4830ecu32, v); }
  { let v: u32 = cpu.imul2_32(cpu.eax, 0x3cu32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x28u32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x4830e8u32, v); }
  { let v: u32 = cpu.imul2_32(cpu.eax, 0x3cu32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x2cu32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { let v: u32 = cpu.imul2_32(cpu.eax, 0x3e8u32); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, cpu.r32(0x30u32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4830f0u32, v); }
  pc = 0x475628; continue;
 }
 0x4755d3 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4830fcu32, v); }
  { let v: u32 = cpu.imul2_32(cpu.eax, 0x3cu32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x28u32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { let v: u32 = cpu.imul2_32(cpu.eax, 0x3cu32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x483058u32)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x2cu32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { let v: u32 = cpu.imul2_32(cpu.eax, 0x3e8u32); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, cpu.r32(0x30u32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x483100u32, v); }
  if !cpu.sf { pc = 0x47560b; continue; }
  pc = 0x4755fe; continue;
 }
 0x4755fe => {
  { let v: u32 = cpu.add32(cpu.eax, 0x5265c00u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x483100u32, v); }
  pc = 0x47561c; continue;
 }
 0x47560b => {
  { let v: u32 = 0x5265c00u32; cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if (cpu.sf != cpu.of) { pc = 0x475622; continue; }
  pc = 0x475614; continue;
 }
 0x475614 => {
  { let v: u32 = cpu.sub32(cpu.eax, cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x483100u32, v); }
  pc = 0x47561c; continue;
 }
 0x47561c => {
  { let v: u32 = cpu.ecx; cpu.w32(0x4830fcu32, v); }
  pc = 0x475622; continue;
 }
 0x475622 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x4830f8u32, v); }
  pc = 0x475628; continue;
 }
 0x475628 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0047562c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x47562c); }
 let mut pc: u32 = 0x47562c;
 loop { match pc {
 0x47562c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x47c2e0u32; cpu.push(v); }
  { let v = 0x46c83cu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x48a954u32); cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if !cpu.zf { pc = 0x47569b; continue; }
  pc = 0x47565d; continue;
 }
 0x47565d => {
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x47bdd8u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x479100u32); cpu.push(0x475671); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x475679; continue; }
  pc = 0x475675; continue;
 }
 0x475675 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x475696; continue;
 }
 0x475679 => {
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x47bdd4u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x4791c8u32); cpu.push(0x47568b); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x475761; continue; }
  pc = 0x475693; continue;
 }
 0x475693 => {
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x475696; continue;
 }
 0x475696 => {
  { let v: u32 = cpu.eax; cpu.w32(0x48a954u32, v); }
  pc = 0x47569b; continue;
 }
 0x47569b => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x4756c4; continue; }
  pc = 0x4756a0; continue;
 }
 0x4756a0 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if !cpu.zf { pc = 0x4756ac; continue; }
  pc = 0x4756a7; continue;
 }
 0x4756a7 => {
  { let v: u32 = cpu.r32(0x48a6e0u32); cpu.eax = v; }
  pc = 0x4756ac; continue;
 }
 0x4756ac => {
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4791c8u32); cpu.push(0x4756bf); cpu.call(t);
  pc = 0x475763; continue;
 }
 0x4756c4 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x475761; continue; }
  pc = 0x4756cd; continue;
 }
 0x4756cd => {
  { cpu.sub32(cpu.r32(0x18u32.wrapping_add(cpu.ebp)), cpu.ebx); }
  if !cpu.zf { pc = 0x4756da; continue; }
  pc = 0x4756d2; continue;
 }
 0x4756d2 => {
  { let v: u32 = cpu.r32(0x48a6f0u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4756da; continue;
 }
 0x4756da => {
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
  let t = cpu.r32(0x479184u32); cpu.push(0x4756f7); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x475761; continue; }
  pc = 0x4756fe; continue;
 }
 0x4756fe => {
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x3u32); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) & 0xfcu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.push(0x475710); f_0046afc0(cpu);
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esp; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x475720); f_00474580(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x475730; continue;
 }
 0x475730 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x475761; continue; }
  pc = 0x475738; continue;
 }
 0x475738 => {
  { let v = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x479184u32); cpu.push(0x47574d); cpu.call(t);
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x475761; continue; }
  pc = 0x475751; continue;
 }
 0x475751 => {
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x479100u32); cpu.push(0x47575f); cpu.call(t);
  pc = 0x475763; continue;
 }
 0x475761 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x475763; continue;
 }
 0x475763 => {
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
pub fn f_00475725(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x475725); }
 let mut pc: u32 = 0x475725;
 loop { match pc {
 0x475725 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00475729(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x475729); }
 let mut pc: u32 = 0x475729;
 loop { match pc {
 0x475729 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.esp = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x475761; continue; }
  pc = 0x475738; continue;
 }
 0x475738 => {
  { let v = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x479184u32); cpu.push(0x47574d); cpu.call(t);
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x475761; continue; }
  pc = 0x475751; continue;
 }
 0x475751 => {
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x479100u32); cpu.push(0x47575f); cpu.call(t);
  pc = 0x475763; continue;
 }
 0x475761 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x475763; continue;
 }
 0x475763 => {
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
pub fn f_00475775(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x475775); }
 let mut pc: u32 = 0x475775;
 loop { match pc {
 0x475775 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x48a674u32)); cpu.w32(0x48a674u32, v); }
  { let v = 0x1000u32; cpu.push(v); }
  cpu.push(0x475785); f_0046c00f(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  if cpu.zf { pc = 0x47579e; continue; }
  pc = 0x475791; continue;
 }
 0x475791 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)) | 0x8u32; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x1000u32; cpu.w32(0x18u32.wrapping_add(cpu.ecx), v); }
  pc = 0x4757af; continue;
 }
 0x47579e => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)) | 0x4u32; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x2u32; cpu.w32(0x18u32.wrapping_add(cpu.ecx), v); }
  pc = 0x4757af; continue;
 }
 0x4757af => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.r32(0x4u32.wrapping_add(cpu.ecx)), 0x0u32); cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004757b9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4757b9); }
 let mut pc: u32 = 0x4757b9;
 loop { match pc {
 0x4757b9 => {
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
  if cpu.zf { pc = 0x4757fe; continue; }
  pc = 0x4757d3; continue;
 }
 0x4757d3 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x4757fa; continue; }
  pc = 0x4757d6; continue;
 }
 0x4757d6 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x4757f6; continue; }
  pc = 0x4757d9; continue;
 }
 0x4757d9 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x4757f2; continue; }
  pc = 0x4757dc; continue;
 }
 0x4757dc => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x4757fe; continue; }
  pc = 0x4757df; continue;
 }
 0x4757df => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x4757ea; continue; }
  pc = 0x4757e3; continue;
 }
 0x4757e3 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x475854; continue; }
  pc = 0x4757e6; continue;
 }
 0x4757e6 => {
  { let v = 0x10u32; cpu.push(v); }
  pc = 0x475800; continue;
 }
 0x4757ea => {
  { let v: u32 = 0x1u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x475854; continue;
 }
 0x4757f2 => {
  { let v = 0x12u32; cpu.push(v); }
  pc = 0x475800; continue;
 }
 0x4757f6 => {
  { let v = 0x11u32; cpu.push(v); }
  pc = 0x475800; continue;
 }
 0x4757fa => {
  { let v = 0x4u32; cpu.push(v); }
  pc = 0x475800; continue;
 }
 0x4757fe => {
  { let v = 0x8u32; cpu.push(v); }
  pc = 0x475800; continue;
 }
 0x475800 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x47580c); f_0047007f(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x475854; continue; }
  pc = 0x475813; continue;
 }
 0x475813 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x10u32); }
  if cpu.zf { pc = 0x47582b; continue; }
  pc = 0x47581b; continue;
 }
 0x47581b => {
  { cpu.sub32(cpu.eax, 0x16u32); }
  if cpu.zf { pc = 0x47582b; continue; }
  pc = 0x475820; continue;
 }
 0x475820 => {
  { cpu.sub32(cpu.eax, 0x1du32); }
  if cpu.zf { pc = 0x47582b; continue; }
  pc = 0x475825; continue;
 }
 0x475825 => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)) & 0xfffffffeu32; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x47583d; continue;
 }
 0x47582b => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.rf64(0x10u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v: u32 = cpu.ecx & 0xffffffe3u32; cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf64(0xffffffd0u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u32 = cpu.ecx | 0x3u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x47583d; continue;
 }
 0x47583d => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffa8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x475851); f_0046fdcc(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x18u32); cpu.esp = v; }
  pc = 0x475854; continue;
 }
 0x475854 => {
  { let v = 0xffffu32; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x475861); f_004703b5(cpu);
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), 0x8u32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x47587c; continue; }
  pc = 0x475868; continue;
 }
 0x475868 => {
  { cpu.sub32(cpu.r32(0x48316cu32), 0x0u32); }
  if !cpu.zf { pc = 0x47587c; continue; }
  pc = 0x475871; continue;
 }
 0x475871 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x475877); f_00475889(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x475884; continue; }
  pc = 0x47587c; continue;
 }
 0x47587c => {
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x475883); f_0047031e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x475884; continue;
 }
 0x475884 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00475889(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x475889); }
 let mut pc: u32 = 0x475889;
 loop { match pc {
 0x475889 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0047588c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x47588c); }
 let mut pc: u32 = 0x47588c;
 loop { match pc {
 0x47588c => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x48af20u32)); }
  if cpu.cf { pc = 0x47589b; continue; }
  pc = 0x475898; continue;
 }
 0x475898 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x47589b => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x48ae20u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.and32(cpu.eax, 0x40u32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004758b5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4758b5); }
 let mut pc: u32 = 0x4758b5;
 loop { match pc {
 0x4758b5 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x48ae08u32; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x479158u32); cpu.push(0x4758c7); cpu.call(t);
  { let v: u32 = cpu.r32(0x47915cu32); cpu.edi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0x48ae04u32), cpu.ebx); }
  if cpu.zf { pc = 0x4758e5; continue; }
  pc = 0x4758d7; continue;
 }
 0x4758d7 => {
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4758da); cpu.call(t);
  { let v = 0x13u32; cpu.push(v); }
  cpu.push(0x4758e1); f_0046eb88(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x4758e5; continue;
 }
 0x4758e5 => {
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4758f0); f_0047590e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x475903; continue; }
  pc = 0x4758f9; continue;
 }
 0x4758f9 => {
  { let v = 0x13u32; cpu.push(v); }
  cpu.push(0x475900); f_0046ebe9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x475906; continue;
 }
 0x475903 => {
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x475906); cpu.call(t);
  pc = 0x475906; continue;
 }
 0x475906 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0047590e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x47590e); }
 let mut pc: u32 = 0x47590e;
 loop { match pc {
 0x47590e => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x47591a; continue; }
  pc = 0x475918; continue;
 }
 0x475918 => {
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x47591a => {
  { cpu.sub32(cpu.r32(0x48a6e0u32), 0x0u32); }
  if !cpu.zf { pc = 0x475935; continue; }
  pc = 0x475923; continue;
 }
 0x475923 => {
  { let v: u16 = cpu.r16(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), 0xffu16); }
  if (!cpu.cf && !cpu.zf) { pc = 0x475967; continue; }
  pc = 0x47592e; continue;
 }
 0x47592e => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x475935 => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x482accu32); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x220u32; cpu.push(v); }
  { let v = cpu.r32(0x48a6f0u32); cpu.push(v); }
  let t = cpu.r32(0x479154u32); cpu.push(0x47595d); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x475967; continue; }
  pc = 0x475961; continue;
 }
 0x475961 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x475975; continue; }
  pc = 0x475967; continue;
 }
 0x475967 => {
  cpu.push(0x47596c); f_0046a481(cpu);
  { let v: u32 = 0x2au32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x475975; continue;
 }
 0x475975 => {
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00475977(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x475977); }
 let mut pc: u32 = 0x475977;
 loop { match pc {
 0x475977 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x48ae08u32; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x479158u32); cpu.push(0x475989); cpu.call(t);
  { let v: u32 = cpu.r32(0x47915cu32); cpu.edi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0x48ae04u32), cpu.ebx); }
  if cpu.zf { pc = 0x4759a7; continue; }
  pc = 0x475999; continue;
 }
 0x475999 => {
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x47599c); cpu.call(t);
  { let v = 0x13u32; cpu.push(v); }
  cpu.push(0x4759a3); f_0046eb88(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x4759a7; continue;
 }
 0x4759a7 => {
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4759b5); f_004759d4(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x4759c9; continue; }
  pc = 0x4759bf; continue;
 }
 0x4759bf => {
  { let v = 0x13u32; cpu.push(v); }
  cpu.push(0x4759c6); f_0046ebe9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4759cc; continue;
 }
 0x4759c9 => {
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4759cc); cpu.call(t);
  pc = 0x4759cc; continue;
 }
 0x4759cc => {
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
pub fn f_004759d4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4759d4); }
 let mut pc: u32 = 0x4759d4;
 loop { match pc {
 0x4759d4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x4759f7; continue; }
  pc = 0x4759e2; continue;
 }
 0x4759e2 => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), cpu.ebx); }
  if cpu.zf { pc = 0x4759f7; continue; }
  pc = 0x4759e7; continue;
 }
 0x4759e7 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x4759fd; continue; }
  pc = 0x4759ed; continue;
 }
 0x4759ed => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x4759f7; continue; }
  pc = 0x4759f4; continue;
 }
 0x4759f4 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x4759f7; continue;
 }
 0x4759f7 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x4759f9; continue;
 }
 0x4759f9 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4759fd => {
  { cpu.sub32(cpu.r32(0x48a6e0u32), cpu.ebx); }
  if !cpu.zf { pc = 0x475a18; continue; }
  pc = 0x475a05; continue;
 }
 0x475a05 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x475a13; continue; }
  pc = 0x475a0c; continue;
 }
 0x475a0c => {
  { let v: u16 = (cpu.eax as u8) as u16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x475a13; continue;
 }
 0x475a13 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x4759f9; continue;
 }
 0x475a18 => {
  { let v: u32 = cpu.r32(0x4828c0u32); cpu.ecx = v; }
  { let v: u32 = (cpu.eax as u8) as u32; cpu.eax = v; }
  { cpu.and8(cpu.r8(0x1u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))), 0x80u8); }
  if cpu.zf { pc = 0x475a76; continue; }
  pc = 0x475a28; continue;
 }
 0x475a28 => {
  { let v: u32 = cpu.r32(0x482accu32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x475a5c; continue; }
  pc = 0x475a32; continue;
 }
 0x475a32 => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x475a66; continue; }
  pc = 0x475a37; continue;
 }
 0x475a37 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), cpu.ebx); }
  { let v: u8 = (!cpu.zf) as u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x9u32; cpu.push(v); }
  { let v = cpu.r32(0x48a6f0u32); cpu.push(v); }
  let t = cpu.r32(0x479184u32); cpu.push(0x475a53); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.r32(0x482accu32); cpu.eax = v; }
  if !cpu.zf { pc = 0x4759f9; continue; }
  pc = 0x475a5c; continue;
 }
 0x475a5c => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), cpu.eax); }
  if cpu.cf { pc = 0x475a66; continue; }
  pc = 0x475a61; continue;
 }
 0x475a61 => {
  { cpu.sub8(cpu.r8(0x1u32.wrapping_add(cpu.esi)), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x4759f9; continue; }
  pc = 0x475a66; continue;
 }
 0x475a66 => {
  cpu.push(0x475a6b); f_0046a481(cpu);
  { let v: u32 = 0x2au32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x4759f9; continue;
 }
 0x475a76 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), cpu.ebx); }
  { let v: u8 = (!cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x9u32; cpu.push(v); }
  { let v = cpu.r32(0x48a6f0u32); cpu.push(v); }
  let t = cpu.r32(0x479184u32); cpu.push(0x475a93); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x475a13; continue; }
  pc = 0x475a9b; continue;
 }
 0x475a9b => {
  pc = 0x475a66; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00475aa0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x475aa0); }
 let mut pc: u32 = 0x475aa0;
 loop { match pc {
 0x475aa0 => {
  { cpu.sub8((cpu.ecx as u8), 0x40u8); }
  if !cpu.cf { pc = 0x475aba; continue; }
  pc = 0x475aa5; continue;
 }
 0x475aa5 => {
  { cpu.sub8((cpu.ecx as u8), 0x20u8); }
  if !cpu.cf { pc = 0x475ab0; continue; }
  pc = 0x475aaa; continue;
 }
 0x475aaa => {
  { let v: u32 = cpu.shld32(cpu.edx, cpu.eax, (cpu.ecx & 0xff)); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, (cpu.ecx & 0xff)); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x475ab0 => {
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8) & 0x1fu8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.shl32(cpu.edx, (cpu.ecx & 0xff)); cpu.edx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x475aba => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.xor32(cpu.edx, cpu.edx); cpu.edx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00475abf(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x475abf); }
 let mut pc: u32 = 0x475abf;
 loop { match pc {
 0x475abf => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0xffffffffu32); }
  { let v = cpu.esi; cpu.push(v); }
  if cpu.zf { pc = 0x475b0b; continue; }
  pc = 0x475aca; continue;
 }
 0x475aca => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and8((cpu.eax as u8), 0x1u8); }
  if !cpu.zf { pc = 0x475add; continue; }
  pc = 0x475ad5; continue;
 }
 0x475ad5 => {
  { cpu.and8((cpu.eax as u8), 0x80u8); }
  if cpu.zf { pc = 0x475b0b; continue; }
  pc = 0x475ad9; continue;
 }
 0x475ad9 => {
  { cpu.and8((cpu.eax as u8), 0x2u8); }
  if !cpu.zf { pc = 0x475b0b; continue; }
  pc = 0x475add; continue;
 }
 0x475add => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esi)), 0x0u32); }
  if !cpu.zf { pc = 0x475aea; continue; }
  pc = 0x475ae3; continue;
 }
 0x475ae3 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x475ae9); f_00475775(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x475aea; continue;
 }
 0x475aea => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x8u32.wrapping_add(cpu.esi))); }
  if !cpu.zf { pc = 0x475afa; continue; }
  pc = 0x475af1; continue;
 }
 0x475af1 => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.esi)), 0x0u32); }
  if !cpu.zf { pc = 0x475b0b; continue; }
  pc = 0x475af7; continue;
 }
 0x475af7 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x475afa; continue;
 }
 0x475afa => {
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.esi)), 0x40u8); }
  if cpu.zf { pc = 0x475b11; continue; }
  pc = 0x475b00; continue;
 }
 0x475b00 => {
  { let v: u32 = cpu.dec32(cpu.r32(0x0u32.wrapping_add(cpu.esi))); cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x475b17; continue; }
  pc = 0x475b08; continue;
 }
 0x475b08 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x475b0b; continue;
 }
 0x475b0b => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x475b0e; continue;
 }
 0x475b0e => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x475b11 => {
  { let v: u32 = cpu.dec32(cpu.r32(0x0u32.wrapping_add(cpu.esi))); cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x475b17; continue;
 }
 0x475b17 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x4u32.wrapping_add(cpu.esi))); cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.eax as u8) & 0xefu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8) | 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, 0xffu32); cpu.eax = v; }
  pc = 0x475b0e; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00475b2d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x475b2d); }
 let mut pc: u32 = 0x475b2d;
 loop { match pc {
 0x475b2d => {
  { let v = 0x4u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x475b3a); f_00475b3e(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00475b3e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x475b3e); }
 let mut pc: u32 = 0x475b3e;
 loop { match pc {
 0x475b3e => {
  { let v: u32 = cpu.r8(0x4u32.wrapping_add(cpu.esp)) as u32; cpu.eax = v; }
  { let v: u8 = cpu.r8(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8(cpu.r8(0x48ace1u32.wrapping_add(cpu.eax)), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x475b6b; continue; }
  pc = 0x475b4f; continue;
 }
 0x475b4f => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esp)), 0x0u32); }
  if cpu.zf { pc = 0x475b64; continue; }
  pc = 0x475b56; continue;
 }
 0x475b56 => {
  { let v: u32 = cpu.r16(0x4828cau32.wrapping_add(cpu.eax.wrapping_mul(2))) as u32; cpu.eax = v; }
  { let v: u32 = cpu.eax & cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  pc = 0x475b66; continue;
 }
 0x475b64 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x475b66; continue;
 }
 0x475b66 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x475b6b; continue; }
  pc = 0x475b6a; continue;
 }
 0x475b6a => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x475b6b => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00475b6f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x475b6f); }
 let mut pc: u32 = 0x475b6f;
 loop { match pc {
 0x475b6f => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0x48a95cu32), cpu.ebx); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.zf { pc = 0x475bbe; continue; }
  pc = 0x475b7c; continue;
 }
 0x475b7c => {
  { let v = 0x47c31cu32; cpu.push(v); }
  let t = cpu.r32(0x47909cu32); cpu.push(0x475b87); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x475bf4; continue; }
  pc = 0x475b8d; continue;
 }
 0x475b8d => {
  { let v: u32 = cpu.r32(0x479098u32); cpu.esi = v; }
  { let v = 0x47c310u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x475b9b); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.eax; cpu.w32(0x48a95cu32, v); }
  if cpu.zf { pc = 0x475bf4; continue; }
  pc = 0x475ba4; continue;
 }
 0x475ba4 => {
  { let v = 0x47c300u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x475bac); cpu.call(t);
  { let v = 0x47c2ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x48a960u32, v); }
  let t = cpu.esi; cpu.push(0x475bb9); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x48a964u32, v); }
  pc = 0x475bbe; continue;
 }
 0x475bbe => {
  { let v: u32 = cpu.r32(0x48a960u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x475bdd; continue; }
  pc = 0x475bc7; continue;
 }
 0x475bc7 => {
  let t = cpu.eax; cpu.push(0x475bc9); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x475bdd; continue; }
  pc = 0x475bcf; continue;
 }
 0x475bcf => {
  { let v: u32 = cpu.r32(0x48a964u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x475bdd; continue; }
  pc = 0x475bd8; continue;
 }
 0x475bd8 => {
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.eax; cpu.push(0x475bdb); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x475bdd; continue;
 }
 0x475bdd => {
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x48a95cu32); cpu.push(0x475bf0); cpu.call(t);
  pc = 0x475bf0; continue;
 }
 0x475bf0 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x475bf4 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x475bf0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00475bf8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x475bf8); }
 let mut pc: u32 = 0x475bf8;
 loop { match pc {
 0x475bf8 => {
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
  pc = 0x475c33; continue;
 }
 0x475c33 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), 0x20u8); }
  if cpu.zf { pc = 0x475c49; continue; }
  pc = 0x475c3a; continue;
 }
 0x475c3a => {
  { cpu.sub8((cpu.ecx as u8), 0x9u8); }
  if cpu.zf { pc = 0x475c49; continue; }
  pc = 0x475c3f; continue;
 }
 0x475c3f => {
  { cpu.sub8((cpu.ecx as u8), 0xau8); }
  if cpu.zf { pc = 0x475c49; continue; }
  pc = 0x475c44; continue;
 }
 0x475c44 => {
  { cpu.sub8((cpu.ecx as u8), 0xdu8); }
  if !cpu.zf { pc = 0x475c4c; continue; }
  pc = 0x475c49; continue;
 }
 0x475c49 => {
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x475c33; continue;
 }
 0x475c4c => {
  { let v = 0x4u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x475c4f; continue;
 }
 0x475c4f => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.eax, 0xbu32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x475ed2; continue; }
  pc = 0x475c5b; continue;
 }
 0x475c5b => {
  pc = cpu.r32(0x476099u32.wrapping_add(cpu.eax.wrapping_mul(4))); continue;
 }
 0x475c62 => {
  { cpu.sub8((cpu.ebx as u8), 0x31u8); }
  if (cpu.sf != cpu.of) { pc = 0x475c73; continue; }
  pc = 0x475c67; continue;
 }
 0x475c67 => {
  { cpu.sub8((cpu.ebx as u8), 0x39u8); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x475c73; continue; }
  pc = 0x475c6c; continue;
 }
 0x475c6c => {
  { let v = 0x3u32; cpu.push(v); }
  pc = 0x475e90; continue;
 }
 0x475c73 => {
  { cpu.sub8((cpu.ebx as u8), cpu.r8(0x482ad0u32)); }
  if !cpu.zf { pc = 0x475c82; continue; }
  pc = 0x475c7b; continue;
 }
 0x475c7b => {
  { let v = 0x5u32; cpu.push(v); }
  pc = 0x475ec8; continue;
 }
 0x475c82 => {
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, 0x2bu32); cpu.eax = v; }
  if cpu.zf { pc = 0x475ca8; continue; }
  pc = 0x475c8a; continue;
 }
 0x475c8a => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x475c9c; continue; }
  pc = 0x475c8e; continue;
 }
 0x475c8e => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x3u32); cpu.eax = v; }
  if !cpu.zf { pc = 0x475f6b; continue; }
  pc = 0x475c97; continue;
 }
 0x475c97 => {
  pc = 0x475d2b; continue;
 }
 0x475c9c => {
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = 0x8000u32; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x475c4f; continue;
 }
 0x475ca8 => {
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x475c4f; continue;
 }
 0x475cb1 => {
  { cpu.sub8((cpu.ebx as u8), 0x31u8); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  if (cpu.sf != cpu.of) { pc = 0x475cbe; continue; }
  pc = 0x475cb9; continue;
 }
 0x475cb9 => {
  { cpu.sub8((cpu.ebx as u8), 0x39u8); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x475c6c; continue; }
  pc = 0x475cbe; continue;
 }
 0x475cbe => {
  { cpu.sub8((cpu.ebx as u8), cpu.r8(0x482ad0u32)); }
  if cpu.zf { pc = 0x475d86; continue; }
  pc = 0x475cca; continue;
 }
 0x475cca => {
  { cpu.sub8((cpu.ebx as u8), 0x2bu8); }
  if cpu.zf { pc = 0x475d00; continue; }
  pc = 0x475ccf; continue;
 }
 0x475ccf => {
  { cpu.sub8((cpu.ebx as u8), 0x2du8); }
  if cpu.zf { pc = 0x475d00; continue; }
  pc = 0x475cd4; continue;
 }
 0x475cd4 => {
  { cpu.sub8((cpu.ebx as u8), 0x30u8); }
  if cpu.zf { pc = 0x475d2b; continue; }
  pc = 0x475cd9; continue;
 }
 0x475cd9 => {
  { cpu.sub8((cpu.ebx as u8), 0x43u8); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x475f6b; continue; }
  pc = 0x475ce2; continue;
 }
 0x475ce2 => {
  { cpu.sub8((cpu.ebx as u8), 0x45u8); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x475cf9; continue; }
  pc = 0x475ce7; continue;
 }
 0x475ce7 => {
  { cpu.sub8((cpu.ebx as u8), 0x63u8); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x475f6b; continue; }
  pc = 0x475cf0; continue;
 }
 0x475cf0 => {
  { cpu.sub8((cpu.ebx as u8), 0x65u8); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x475f6b; continue; }
  pc = 0x475cf9; continue;
 }
 0x475cf9 => {
  { let v = 0x6u32; cpu.push(v); }
  pc = 0x475ec8; continue;
 }
 0x475d00 => {
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v = 0xbu32; cpu.push(v); }
  pc = 0x475ec8; continue;
 }
 0x475d08 => {
  { cpu.sub8((cpu.ebx as u8), 0x31u8); }
  if (cpu.sf != cpu.of) { pc = 0x475d16; continue; }
  pc = 0x475d0d; continue;
 }
 0x475d0d => {
  { cpu.sub8((cpu.ebx as u8), 0x39u8); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x475c6c; continue; }
  pc = 0x475d16; continue;
 }
 0x475d16 => {
  { cpu.sub8((cpu.ebx as u8), cpu.r8(0x482ad0u32)); }
  if cpu.zf { pc = 0x475c7b; continue; }
  pc = 0x475d22; continue;
 }
 0x475d22 => {
  { cpu.sub8((cpu.ebx as u8), 0x30u8); }
  if !cpu.zf { pc = 0x475ee0; continue; }
  pc = 0x475d2b; continue;
 }
 0x475d2b => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  pc = 0x475c4f; continue;
 }
 0x475d32 => {
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x475d35; continue;
 }
 0x475d35 => {
  { cpu.sub32(cpu.r32(0x482accu32), cpu.edx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x475d4e; continue; }
  pc = 0x475d3d; continue;
 }
 0x475d3d => {
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x475d47); f_0046f424(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  pc = 0x475d5c; continue;
 }
 0x475d4e => {
  { let v: u32 = cpu.r32(0x4828c0u32); cpu.ecx = v; }
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & cpu.esi; cpu.eax = v; }
  pc = 0x475d5c; continue;
 }
 0x475d5c => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x475d7e; continue; }
  pc = 0x475d60; continue;
 }
 0x475d60 => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x19u32); }
  if !cpu.cf { pc = 0x475d76; continue; }
  pc = 0x475d66; continue;
 }
 0x475d66 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ebx as u8).wrapping_sub(0x30u8); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x475d79; continue;
 }
 0x475d76 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x475d79; continue;
 }
 0x475d79 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x475d35; continue;
 }
 0x475d7e => {
  { cpu.sub8((cpu.ebx as u8), cpu.r8(0x482ad0u32)); }
  if !cpu.zf { pc = 0x475ded; continue; }
  pc = 0x475d86; continue;
 }
 0x475d86 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x475c4f; continue;
 }
 0x475d8d => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x475da6; continue; }
  pc = 0x475d99; continue;
 }
 0x475d99 => {
  { cpu.sub8((cpu.ebx as u8), 0x30u8); }
  if !cpu.zf { pc = 0x475da6; continue; }
  pc = 0x475d9e; continue;
 }
 0x475d9e => {
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x475d99; continue;
 }
 0x475da6 => {
  { cpu.sub32(cpu.r32(0x482accu32), cpu.edx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x475dbf; continue; }
  pc = 0x475dae; continue;
 }
 0x475dae => {
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x475db8); f_0046f424(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  pc = 0x475dcd; continue;
 }
 0x475dbf => {
  { let v: u32 = cpu.r32(0x4828c0u32); cpu.ecx = v; }
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & cpu.esi; cpu.eax = v; }
  pc = 0x475dcd; continue;
 }
 0x475dcd => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x475ded; continue; }
  pc = 0x475dd1; continue;
 }
 0x475dd1 => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x19u32); }
  if !cpu.cf { pc = 0x475de8; continue; }
  pc = 0x475dd7; continue;
 }
 0x475dd7 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ebx as u8).wrapping_sub(0x30u8); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x475de8; continue;
 }
 0x475de8 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x475da6; continue;
 }
 0x475ded => {
  { cpu.sub8((cpu.ebx as u8), 0x2bu8); }
  if cpu.zf { pc = 0x475d00; continue; }
  pc = 0x475df6; continue;
 }
 0x475df6 => {
  { cpu.sub8((cpu.ebx as u8), 0x2du8); }
  if cpu.zf { pc = 0x475d00; continue; }
  pc = 0x475dff; continue;
 }
 0x475dff => {
  pc = 0x475cd9; continue;
 }
 0x475e04 => {
  { cpu.sub32(cpu.r32(0x482accu32), cpu.edx); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x475e20; continue; }
  pc = 0x475e0f; continue;
 }
 0x475e0f => {
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x475e19); f_0046f424(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  pc = 0x475e2e; continue;
 }
 0x475e20 => {
  { let v: u32 = cpu.r32(0x4828c0u32); cpu.ecx = v; }
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & cpu.esi; cpu.eax = v; }
  pc = 0x475e2e; continue;
 }
 0x475e2e => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x475ee0; continue; }
  pc = 0x475e36; continue;
 }
 0x475e36 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x475e91; continue;
 }
 0x475e3a => {
  { let v: u32 = 0xfffffffeu32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { cpu.sub8((cpu.ebx as u8), 0x31u8); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  if (cpu.sf != cpu.of) { pc = 0x475e4a; continue; }
  pc = 0x475e45; continue;
 }
 0x475e45 => {
  { cpu.sub8((cpu.ebx as u8), 0x39u8); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x475e8e; continue; }
  pc = 0x475e4a; continue;
 }
 0x475e4a => {
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, 0x2bu32); cpu.eax = v; }
  if cpu.zf { pc = 0x475ec6; continue; }
  pc = 0x475e52; continue;
 }
 0x475e52 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x475eba; continue; }
  pc = 0x475e56; continue;
 }
 0x475e56 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x3u32); cpu.eax = v; }
  if !cpu.zf { pc = 0x475f6e; continue; }
  pc = 0x475e5f; continue;
 }
 0x475e5f => {
  { let v = 0x8u32; cpu.push(v); }
  pc = 0x475ec8; continue;
 }
 0x475e63 => {
  { let v: u32 = cpu.edx; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x475e66; continue;
 }
 0x475e66 => {
  { cpu.sub8((cpu.ebx as u8), 0x30u8); }
  if !cpu.zf { pc = 0x475e70; continue; }
  pc = 0x475e6b; continue;
 }
 0x475e6b => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x475e66; continue;
 }
 0x475e70 => {
  { cpu.sub8((cpu.ebx as u8), 0x31u8); }
  if (cpu.sf != cpu.of) { pc = 0x475f6b; continue; }
  pc = 0x475e79; continue;
 }
 0x475e79 => {
  { cpu.sub8((cpu.ebx as u8), 0x39u8); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x475f6b; continue; }
  pc = 0x475e82; continue;
 }
 0x475e82 => {
  pc = 0x475e8e; continue;
 }
 0x475e84 => {
  { cpu.sub8((cpu.ebx as u8), 0x31u8); }
  if (cpu.sf != cpu.of) { pc = 0x475e97; continue; }
  pc = 0x475e89; continue;
 }
 0x475e89 => {
  { cpu.sub8((cpu.ebx as u8), 0x39u8); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x475e97; continue; }
  pc = 0x475e8e; continue;
 }
 0x475e8e => {
  { let v = 0x9u32; cpu.push(v); }
  pc = 0x475e90; continue;
 }
 0x475e90 => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x475e91; continue;
 }
 0x475e91 => {
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  pc = 0x475c4f; continue;
 }
 0x475e97 => {
  { cpu.sub8((cpu.ebx as u8), 0x30u8); }
  if !cpu.zf { pc = 0x475ee0; continue; }
  pc = 0x475e9c; continue;
 }
 0x475e9c => {
  pc = 0x475e5f; continue;
 }
 0x475e9e => {
  { cpu.sub32(cpu.r32(0x20u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x475ece; continue; }
  pc = 0x475ea4; continue;
 }
 0x475ea4 => {
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v: u32 = cpu.sub32(cpu.eax, 0x2bu32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x475ec6; continue; }
  pc = 0x475eb2; continue;
 }
 0x475eb2 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x475f6e; continue; }
  pc = 0x475eba; continue;
 }
 0x475eba => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v = 0x7u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x475c4f; continue;
 }
 0x475ec6 => {
  { let v = 0x7u32; cpu.push(v); }
  pc = 0x475ec8; continue;
 }
 0x475ec8 => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x475c4f; continue;
 }
 0x475ece => {
  { let v = 0xau32; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x475ed2; continue;
 }
 0x475ed2 => {
  { cpu.sub32(cpu.eax, 0xau32); }
  if cpu.zf { pc = 0x475f70; continue; }
  pc = 0x475edb; continue;
 }
 0x475edb => {
  pc = 0x475c4f; continue;
 }
 0x475ee0 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  pc = 0x475f70; continue;
 }
 0x475ee8 => {
  { let v: u32 = 0x1u32; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x475ef1; continue;
 }
 0x475ef1 => {
  { cpu.sub32(cpu.r32(0x482accu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x475f09; continue; }
  pc = 0x475efa; continue;
 }
 0x475efa => {
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x475f05); f_0046f424(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x475f18; continue;
 }
 0x475f09 => {
  { let v: u32 = cpu.r32(0x4828c0u32); cpu.ecx = v; }
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x4u32; cpu.eax = v; }
  pc = 0x475f18; continue;
 }
 0x475f18 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x475f38; continue; }
  pc = 0x475f1c; continue;
 }
 0x475f1c => {
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0xffffffd0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x1450u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x475f33; continue; }
  pc = 0x475f2e; continue;
 }
 0x475f2e => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x475ef1; continue;
 }
 0x475f33 => {
  { let v: u32 = 0x1451u32; cpu.esi = v; }
  pc = 0x475f38; continue;
 }
 0x475f38 => {
  { let v: u32 = cpu.esi; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x475f3b; continue;
 }
 0x475f3b => {
  { cpu.sub32(cpu.r32(0x482accu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x475f53; continue; }
  pc = 0x475f44; continue;
 }
 0x475f44 => {
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x475f4f); f_0046f424(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x475f62; continue;
 }
 0x475f53 => {
  { let v: u32 = cpu.r32(0x4828c0u32); cpu.ecx = v; }
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x4u32; cpu.eax = v; }
  pc = 0x475f62; continue;
 }
 0x475f62 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x475f6b; continue; }
  pc = 0x475f66; continue;
 }
 0x475f66 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x475f3b; continue;
 }
 0x475f6b => {
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  pc = 0x475f70; continue;
 }
 0x475f6e => {
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  pc = 0x475f70; continue;
 }
 0x475f70 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if cpu.zf { pc = 0x476058; continue; }
  pc = 0x475f7f; continue;
 }
 0x475f7f => {
  { let v = 0x18u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), cpu.eax); }
  if (cpu.cf || cpu.zf) { pc = 0x475f9c; continue; }
  pc = 0x475f87; continue;
 }
 0x475f87 => {
  { cpu.sub8(cpu.r8(0xffffffbbu32.wrapping_add(cpu.ebp)), 0x5u8); }
  if (cpu.sf != cpu.of) { pc = 0x475f90; continue; }
  pc = 0x475f8d; continue;
 }
 0x475f8d => {
  { let v: u8 = cpu.inc8(cpu.r8(0xffffffbbu32.wrapping_add(cpu.ebp))); cpu.w8(0xffffffbbu32.wrapping_add(cpu.ebp), v); }
  pc = 0x475f90; continue;
 }
 0x475f90 => {
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x475f9f; continue;
 }
 0x475f9c => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x475f9f; continue;
 }
 0x475f9f => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if (cpu.cf || cpu.zf) { pc = 0x47604e; continue; }
  pc = 0x475fa9; continue;
 }
 0x475fa9 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); }
  if !cpu.zf { pc = 0x475fb7; continue; }
  pc = 0x475faf; continue;
 }
 0x475faf => {
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x475fa9; continue;
 }
 0x475fb7 => {
  { let v: u32 = 0xffffffc0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffa4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x475fc7); f_00476362(cpu);
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)), cpu.ecx); }
  if (cpu.sf == cpu.of) { pc = 0x475fd6; continue; }
  pc = 0x475fd4; continue;
 }
 0x475fd4 => {
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  pc = 0x475fd6; continue;
 }
 0x475fd6 => {
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)), cpu.ecx); }
  if !cpu.zf { pc = 0x475fe1; continue; }
  pc = 0x475fde; continue;
 }
 0x475fde => {
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x18u32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  pc = 0x475fe1; continue;
 }
 0x475fe1 => {
  { cpu.sub32(cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)), cpu.ecx); }
  if !cpu.zf { pc = 0x475fe9; continue; }
  pc = 0x475fe6; continue;
 }
 0x475fe6 => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.r32(0x1cu32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  pc = 0x475fe9; continue;
 }
 0x475fe9 => {
  { cpu.sub32(cpu.eax, 0x1450u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x476020; continue; }
  pc = 0x475ff0; continue;
 }
 0x475ff0 => {
  { let v: u32 = 0x1u32; cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x475ff7; continue;
 }
 0x475ff7 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  pc = 0x476003; continue;
 }
 0x476003 => {
  { cpu.sub32(cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x476069; continue; }
  pc = 0x476009; continue;
 }
 0x476009 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = 0x7fffu32; cpu.eax = v; }
  { let v: u32 = 0x80000000u32; cpu.esi = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = 0x2u32; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x47607e; continue;
 }
 0x476020 => {
  { cpu.sub32(cpu.eax, 0xffffebb0u32); }
  if (cpu.sf == cpu.of) { pc = 0x476030; continue; }
  pc = 0x476027; continue;
 }
 0x476027 => {
  { let v: u32 = 0x1u32; cpu.w32(0xffffffd0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x475ff7; continue;
 }
 0x476030 => {
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffc0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x47603d); f_00476959(cpu);
  { let v: u32 = cpu.r32(0xffffffc0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffc2u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xffffffc6u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xffffffcau32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x476003; continue;
 }
 0x47604e => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x476003; continue;
 }
 0x476058 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = 0x4u32; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x47607e; continue;
 }
 0x476069 => {
  { cpu.sub32(cpu.r32(0xffffffd0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x47607e; continue; }
  pc = 0x47606f; continue;
 }
 0x47606f => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x47607e; continue;
 }
 0x47607e => {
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
pub fn f_004760c9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4760c9); }
 let mut pc: u32 = 0x4760c9;
 loop { match pc {
 0x4760c9 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  if cpu.zf { pc = 0x476144; continue; }
  pc = 0x4760dd; continue;
 }
 0x4760dd => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x476127; continue; }
  pc = 0x4760e1; continue;
 }
 0x4760e1 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x4u32); cpu.eax = v; }
  if cpu.zf { pc = 0x476127; continue; }
  pc = 0x4760e6; continue;
 }
 0x4760e6 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x3u32); cpu.eax = v; }
  if cpu.zf { pc = 0x476127; continue; }
  pc = 0x4760eb; continue;
 }
 0x4760eb => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x4u32); cpu.eax = v; }
  if cpu.zf { pc = 0x47611a; continue; }
  pc = 0x4760f0; continue;
 }
 0x4760f0 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x6u32); cpu.eax = v; }
  if cpu.zf { pc = 0x47610d; continue; }
  pc = 0x4760f5; continue;
 }
 0x4760f5 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x476100; continue; }
  pc = 0x4760f8; continue;
 }
 0x4760f8 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x476246; continue;
 }
 0x476100 => {
  { let v: u32 = cpu.r32(0x48a970u32); cpu.ebx = v; }
  { let v: u32 = 0x48a970u32; cpu.edi = v; }
  pc = 0x47614f; continue;
 }
 0x47610d => {
  { let v: u32 = cpu.r32(0x48a96cu32); cpu.ebx = v; }
  { let v: u32 = 0x48a96cu32; cpu.edi = v; }
  pc = 0x47614f; continue;
 }
 0x47611a => {
  { let v: u32 = cpu.r32(0x48a974u32); cpu.ebx = v; }
  { let v: u32 = 0x48a974u32; cpu.edi = v; }
  pc = 0x47614f; continue;
 }
 0x476127 => {
  cpu.push(0x47612c); f_0046ea13(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v = cpu.r32(0x50u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x476139); f_0047624b(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x8u32); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = v; }
  pc = 0x476161; continue;
 }
 0x476144 => {
  { let v: u32 = cpu.r32(0x48a968u32); cpu.ebx = v; }
  { let v: u32 = 0x48a968u32; cpu.edi = v; }
  pc = 0x47614f; continue;
 }
 0x47614f => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x47615d); f_0046eb88(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x476161; continue;
 }
 0x476161 => {
  { cpu.sub32(cpu.ebx, 0x1u32); }
  if !cpu.zf { pc = 0x47617c; continue; }
  pc = 0x476166; continue;
 }
 0x476166 => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x476244; continue; }
  pc = 0x476170; continue;
 }
 0x476170 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x476176); f_0046ebe9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x476244; continue;
 }
 0x47617c => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.sub32(cpu.ebx, cpu.ecx); }
  if !cpu.zf { pc = 0x476196; continue; }
  pc = 0x476182; continue;
 }
 0x476182 => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), cpu.ecx); }
  if cpu.zf { pc = 0x47618f; continue; }
  pc = 0x476187; continue;
 }
 0x476187 => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x47618e); f_0046ebe9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x47618f; continue;
 }
 0x47618f => {
  { let v = 0x3u32; cpu.push(v); }
  cpu.push(0x476196); f_0046c952(cpu);
  pc = 0x476196; continue;
 }
 0x476196 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x8u32); }
  if cpu.zf { pc = 0x4761a8; continue; }
  pc = 0x47619e; continue;
 }
 0x47619e => {
  { cpu.sub32(cpu.eax, 0xbu32); }
  if cpu.zf { pc = 0x4761a8; continue; }
  pc = 0x4761a3; continue;
 }
 0x4761a3 => {
  { cpu.sub32(cpu.eax, 0x4u32); }
  if !cpu.zf { pc = 0x4761c3; continue; }
  pc = 0x4761a8; continue;
 }
 0x4761a8 => {
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { cpu.sub32(cpu.eax, 0x8u32); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x54u32.wrapping_add(cpu.esi), v); }
  if !cpu.zf { pc = 0x4761ff; continue; }
  pc = 0x4761b6; continue;
 }
 0x4761b6 => {
  { let v: u32 = cpu.r32(0x58u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = 0x8cu32; cpu.w32(0x58u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4761c3; continue;
 }
 0x4761c3 => {
  { cpu.sub32(cpu.eax, 0x8u32); }
  if !cpu.zf { pc = 0x4761ff; continue; }
  pc = 0x4761c8; continue;
 }
 0x4761c8 => {
  { let v: u32 = cpu.r32(0x482e78u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x482e7cu32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x476201; continue; }
  pc = 0x4761d9; continue;
 }
 0x4761d9 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  pc = 0x4761df; continue;
 }
 0x4761df => {
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0xcu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1))) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x482e78u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x482e7cu32); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.edx); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, cpu.edi); }
  if (cpu.sf != cpu.of) { pc = 0x4761df; continue; }
  pc = 0x4761fd; continue;
 }
 0x4761fd => {
  pc = 0x476201; continue;
 }
 0x4761ff => {
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x476201; continue;
 }
 0x476201 => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x47620f; continue; }
  pc = 0x476207; continue;
 }
 0x476207 => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x47620e); f_0046ebe9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x47620f; continue;
 }
 0x47620f => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0x8u32); }
  if !cpu.zf { pc = 0x476220; continue; }
  pc = 0x476215; continue;
 }
 0x476215 => {
  { let v = cpu.r32(0x58u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = 0x8u32; cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x47621c); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x476232; continue;
 }
 0x476220 => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x476225); cpu.call(t);
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0xbu32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x476232; continue; }
  pc = 0x47622c; continue;
 }
 0x47622c => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0x4u32); }
  if !cpu.zf { pc = 0x476244; continue; }
  pc = 0x476232; continue;
 }
 0x476232 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0x8u32); }
  { let v: u32 = cpu.eax; cpu.w32(0x54u32.wrapping_add(cpu.esi), v); }
  if !cpu.zf { pc = 0x476244; continue; }
  pc = 0x47623e; continue;
 }
 0x47623e => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x58u32.wrapping_add(cpu.esi), v); }
  pc = 0x476244; continue;
 }
 0x476244 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x476246; continue;
 }
 0x476246 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0047624b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x47624b); }
 let mut pc: u32 = 0x47624b;
 loop { match pc {
 0x47624b => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x482e84u32); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.edx)), cpu.esi); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  if cpu.zf { pc = 0x476274; continue; }
  pc = 0x476262; continue;
 }
 0x476262 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.edi.wrapping_mul(4)); cpu.edi = v; }
  pc = 0x476268; continue;
 }
 0x476268 => {
  { let v: u32 = cpu.eax.wrapping_add(0xcu32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if !cpu.cf { pc = 0x476274; continue; }
  pc = 0x47626f; continue;
 }
 0x47626f => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.eax)), cpu.esi); }
  if !cpu.zf { pc = 0x476268; continue; }
  pc = 0x476274; continue;
 }
 0x476274 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.cf { pc = 0x476283; continue; }
  pc = 0x47627e; continue;
 }
 0x47627e => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.eax)), cpu.esi); }
  if cpu.zf { pc = 0x476285; continue; }
  pc = 0x476283; continue;
 }
 0x476283 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x476285; continue;
 }
 0x476285 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00476288(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x476288); }
 let mut pc: u32 = 0x476288;
 loop { match pc {
 0x476288 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.edx); }
  if cpu.cf { pc = 0x47629e; continue; }
  pc = 0x47629a; continue;
 }
 0x47629a => {
  { cpu.sub32(cpu.ecx, cpu.esi); }
  if !cpu.cf { pc = 0x4762a1; continue; }
  pc = 0x47629e; continue;
 }
 0x47629e => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x4762a1; continue;
 }
 0x4762a1 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004762a9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4762a9); }
 let mut pc: u32 = 0x4762a9;
 loop { match pc {
 0x4762a9 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x4762bd); f_00476288(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4762db; continue; }
  pc = 0x4762c4; continue;
 }
 0x4762c4 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(v); }
  cpu.push(0x4762d1); f_00476288(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4762db; continue; }
  pc = 0x4762d8; continue;
 }
 0x4762d8 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x8u32.wrapping_add(cpu.esi))); cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x4762db; continue;
 }
 0x4762db => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(v); }
  cpu.push(0x4762e9); f_00476288(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4762f3; continue; }
  pc = 0x4762f0; continue;
 }
 0x4762f0 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x8u32.wrapping_add(cpu.esi))); cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x4762f3; continue;
 }
 0x4762f3 => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(v); }
  cpu.push(0x476301); f_00476288(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00476307(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x476307); }
 let mut pc: u32 = 0x476307;
 loop { match pc {
 0x476307 => {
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
pub fn f_00476335(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x476335); }
 let mut pc: u32 = 0x476335;
 loop { match pc {
 0x476335 => {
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
pub fn f_00476362(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x476362); }
 let mut pc: u32 = 0x476362;
 loop { match pc {
 0x476362 => {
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
  if (cpu.cf || cpu.zf) { pc = 0x4763d6; continue; }
  pc = 0x476385; continue;
 }
 0x476385 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  pc = 0x476389; continue;
 }
 0x476389 => {
  { let v: u32 = cpu.ebx; cpu.esi = v; }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { cpu.movs(4, false); }
  { cpu.movs(4, false); }
  { let v = cpu.ebx; cpu.push(v); }
  { cpu.movs(4, false); }
  cpu.push(0x476397); f_00476307(cpu);
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x47639d); f_00476307(cpu);
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4763a7); f_004762a9(cpu);
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4763ad); f_00476307(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4763c8); f_004762a9(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x1cu32); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x8u32.wrapping_add(cpu.ebp))); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.dec32(cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x476389; continue; }
  pc = 0x4763d3; continue;
 }
 0x4763d3 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x4763d6; continue;
 }
 0x4763d6 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebx)), cpu.edx); }
  if !cpu.zf { pc = 0x476403; continue; }
  pc = 0x4763db; continue;
 }
 0x4763db => {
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
  pc = 0x4763d6; continue;
 }
 0x476403 => {
  { let v: u32 = 0x8000u32; cpu.esi = v; }
  pc = 0x476408; continue;
 }
 0x476408 => {
  { cpu.and32(cpu.r32(0x8u32.wrapping_add(cpu.ebx)), cpu.esi); }
  if !cpu.zf { pc = 0x47641d; continue; }
  pc = 0x47640d; continue;
 }
 0x47640d => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x476413); f_00476307(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)).wrapping_add(0xffffu32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x476408; continue;
 }
 0x47641d => {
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
pub fn f_00476429(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x476429); }
 let mut pc: u32 = 0x476429;
 loop { match pc {
 0x476429 => {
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
  if cpu.zf { pc = 0x47648b; continue; }
  pc = 0x476485; continue;
 }
 0x476485 => {
  { let v: u8 = 0x2du8; cpu.w8(0x2u32.wrapping_add(cpu.ebx), v); }
  pc = 0x47648f; continue;
 }
 0x47648b => {
  { let v: u8 = 0x20u8; cpu.w8(0x2u32.wrapping_add(cpu.ebx), v); }
  pc = 0x47648f; continue;
 }
 0x47648f => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { cpu.and16((cpu.edx as u16), (cpu.edx as u16)); }
  if !cpu.zf { pc = 0x4764b5; continue; }
  pc = 0x476497; continue;
 }
 0x476497 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { pc = 0x4764b5; continue; }
  pc = 0x47649b; continue;
 }
 0x47649b => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), cpu.edi); }
  if !cpu.zf { pc = 0x4764b5; continue; }
  pc = 0x4764a0; continue;
 }
 0x4764a0 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.ebx)) & 0x0u16; cpu.w16(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = 0x20u8; cpu.w8(0x2u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = 0x1u8; cpu.w8(0x3u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = 0x30u8; cpu.w8(0x4u32.wrapping_add(cpu.ebx), v); }
  pc = 0x4766b3; continue;
 }
 0x4764b5 => {
  { cpu.sub16((cpu.edx as u16), (cpu.esi as u16)); }
  if !cpu.zf { pc = 0x476534; continue; }
  pc = 0x4764ba; continue;
 }
 0x4764ba => {
  { let v: u32 = 0x80000000u32; cpu.eax = v; }
  { let v: u16 = 0x1u16; cpu.w16(0x0u32.wrapping_add(cpu.ebx), v); }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if !cpu.zf { pc = 0x4764ce; continue; }
  pc = 0x4764c8; continue;
 }
 0x4764c8 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x4764dd; continue; }
  pc = 0x4764ce; continue;
 }
 0x4764ce => {
  { cpu.and32(cpu.edi, 0x40000000u32); }
  if !cpu.zf { pc = 0x4764dd; continue; }
  pc = 0x4764d6; continue;
 }
 0x4764d6 => {
  { let v = 0x47c340u32; cpu.push(v); }
  pc = 0x476523; continue;
 }
 0x4764dd => {
  { cpu.and16((cpu.ecx as u16), (cpu.ecx as u16)); }
  if cpu.zf { pc = 0x4764f7; continue; }
  pc = 0x4764e2; continue;
 }
 0x4764e2 => {
  { cpu.sub32(cpu.edi, 0xc0000000u32); }
  if !cpu.zf { pc = 0x4764f7; continue; }
  pc = 0x4764ea; continue;
 }
 0x4764ea => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x47651e; continue; }
  pc = 0x4764f0; continue;
 }
 0x4764f0 => {
  { let v = 0x47c338u32; cpu.push(v); }
  pc = 0x476506; continue;
 }
 0x4764f7 => {
  { cpu.sub32(cpu.edi, cpu.eax); }
  if !cpu.zf { pc = 0x47651e; continue; }
  pc = 0x4764fb; continue;
 }
 0x4764fb => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x47651e; continue; }
  pc = 0x476501; continue;
 }
 0x476501 => {
  { let v = 0x47c330u32; cpu.push(v); }
  pc = 0x476506; continue;
 }
 0x476506 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x47650f); f_00474e60(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u8 = 0x5u8; cpu.w8(0x3u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x476515; continue;
 }
 0x476515 => {
  { let v: u32 = cpu.and32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x47668c; continue;
 }
 0x47651e => {
  { let v = 0x47c328u32; cpu.push(v); }
  pc = 0x476523; continue;
 }
 0x476523 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x47652c); f_00474e60(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u8 = 0x6u8; cpu.w8(0x3u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x476515; continue;
 }
 0x476534 => {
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
  cpu.push(0x47657a); f_00476959(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub16(cpu.r16(0xfffffffau32.wrapping_add(cpu.ebp)), 0x3fffu16); }
  if cpu.cf { pc = 0x476595; continue; }
  pc = 0x476585; continue;
 }
 0x476585 => {
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x476593); f_00476739(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x476595; continue;
 }
 0x476595 => {
  { cpu.and8(cpu.r8(0x18u32.wrapping_add(cpu.ebp)), 0x1u8); }
  { let v: u16 = (cpu.esi as u16); cpu.w16(0x0u32.wrapping_add(cpu.ebx), v); }
  if cpu.zf { pc = 0x4765af; continue; }
  pc = 0x47659e; continue;
 }
 0x47659e => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = (cpu.esi as u16) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.eax); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4765b2; continue; }
  pc = 0x4765aa; continue;
 }
 0x4765aa => {
  pc = 0x4764a0; continue;
 }
 0x4765af => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  pc = 0x4765b2; continue;
 }
 0x4765b2 => {
  { cpu.sub32(cpu.edi, 0x15u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4765ba; continue; }
  pc = 0x4765b7; continue;
 }
 0x4765b7 => {
  { let v = 0x15u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x4765ba; continue;
 }
 0x4765ba => {
  { let v: u32 = cpu.r16(0xfffffffau32.wrapping_add(cpu.ebp)) as u32; cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_sub(0x3ffeu32); cpu.esi = v; }
  { let v: u16 = cpu.r16(0xfffffffau32.wrapping_add(cpu.ebp)) & 0x0u16; cpu.w16(0xfffffffau32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x8u32; cpu.w32(0x1cu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4765d0; continue;
 }
 0x4765d0 => {
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4765d9); f_00476307(cpu);
  { let v: u32 = cpu.dec32(cpu.r32(0x1cu32.wrapping_add(cpu.ebp))); cpu.w32(0x1cu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x4765d0; continue; }
  pc = 0x4765df; continue;
 }
 0x4765df => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.sf == cpu.of) { pc = 0x4765fa; continue; }
  pc = 0x4765e3; continue;
 }
 0x4765e3 => {
  { let v: u32 = cpu.neg32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.and32(cpu.esi, 0xffu32); cpu.esi = v; }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4765fa; continue; }
  pc = 0x4765ed; continue;
 }
 0x4765ed => {
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4765f6); f_00476335(cpu);
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x4765ed; continue; }
  pc = 0x4765fa; continue;
 }
 0x4765fa => {
  { let v: u32 = 0x1u32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.ebp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x476657; continue; }
  pc = 0x476607; continue;
 }
 0x476607 => {
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  pc = 0x47660a; continue;
 }
 0x47660a => {
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.esi = v; }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { cpu.movs(4, false); }
  { cpu.movs(4, false); }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { cpu.movs(4, false); }
  cpu.push(0x47661c); f_00476307(cpu);
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x476625); f_00476307(cpu);
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x476632); f_004762a9(cpu);
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x47663b); f_00476307(cpu);
  { let v: u8 = cpu.r8(0xfffffffbu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0xfffffffbu32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0xfffffffbu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x30u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.r32(0x1cu32.wrapping_add(cpu.ebp))); cpu.w32(0x1cu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.dec32(cpu.r32(0x14u32.wrapping_add(cpu.ebp))); cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  if !cpu.zf { pc = 0x47660a; continue; }
  pc = 0x476654; continue;
 }
 0x476654 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x476657; continue;
 }
 0x476657 => {
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { cpu.sub8((cpu.ecx as u8), 0x35u8); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebx); cpu.ecx = v; }
  if (cpu.sf != cpu.of) { pc = 0x476694; continue; }
  pc = 0x476664; continue;
 }
 0x476664 => {
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.cf { pc = 0x476677; continue; }
  pc = 0x476668; continue;
 }
 0x476668 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x39u8); }
  if !cpu.zf { pc = 0x476673; continue; }
  pc = 0x47666d; continue;
 }
 0x47666d => {
  { let v: u8 = 0x30u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  pc = 0x476664; continue;
 }
 0x476673 => {
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.cf { pc = 0x47667b; continue; }
  pc = 0x476677; continue;
 }
 0x476677 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u16 = cpu.inc16(cpu.r16(0x0u32.wrapping_add(cpu.ebx))); cpu.w16(0x0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x47667b; continue;
 }
 0x47667b => {
  { let v: u8 = cpu.inc8(cpu.r8(0x0u32.wrapping_add(cpu.eax))); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x47667d; continue;
 }
 0x47667d => {
  { let v: u8 = (cpu.eax as u8).wrapping_sub((cpu.ebx as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_sub(0x3u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = (cpu.eax as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u8 = cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(1))), 0x0u8); cpu.w8(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(1)), v); }
  pc = 0x47668c; continue;
 }
 0x47668c => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x47668f; continue;
 }
 0x47668f => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x476694 => {
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.cf { pc = 0x4766a4; continue; }
  pc = 0x476698; continue;
 }
 0x476698 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x30u8); }
  if !cpu.zf { pc = 0x4766a0; continue; }
  pc = 0x47669d; continue;
 }
 0x47669d => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  pc = 0x476694; continue;
 }
 0x4766a0 => {
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.cf { pc = 0x47667d; continue; }
  pc = 0x4766a4; continue;
 }
 0x4766a4 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.ebx)) & 0x0u16; cpu.w16(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = 0x20u8; cpu.w8(0x2u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = 0x1u8; cpu.w8(0x3u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = 0x30u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x4766b3; continue;
 }
 0x4766b3 => {
  { let v: u8 = cpu.and8(cpu.r8(0x5u32.wrapping_add(cpu.ebx)), 0x0u8); cpu.w8(0x5u32.wrapping_add(cpu.ebx), v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x47668f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004766bc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4766bc); }
 let mut pc: u32 = 0x4766bc;
 loop { match pc {
 0x4766bc => {
  { cpu.sub32(cpu.r32(0x48bf44u32), 0x0u32); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x48a650u32); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  if cpu.zf { pc = 0x476733; continue; }
  pc = 0x4766ce; continue;
 }
 0x4766ce => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x4766ed; continue; }
  pc = 0x4766d2; continue;
 }
 0x4766d2 => {
  { cpu.sub32(cpu.r32(0x48a658u32), cpu.esi); }
  if cpu.zf { pc = 0x476733; continue; }
  pc = 0x4766da; continue;
 }
 0x4766da => {
  cpu.push(0x4766df); f_00476a14(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x476733; continue; }
  pc = 0x4766e3; continue;
 }
 0x4766e3 => {
  { let v: u32 = cpu.r32(0x48a650u32); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x476733; continue; }
  pc = 0x4766ed; continue;
 }
 0x4766ed => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x476733; continue; }
  pc = 0x4766f5; continue;
 }
 0x4766f5 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4766fb); f_0046d830(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x4766fe; continue;
 }
 0x4766fe => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x476733; continue; }
  pc = 0x476704; continue;
 }
 0x476704 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x47670a); f_0046d830(cpu);
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if (cpu.cf || cpu.zf) { pc = 0x476726; continue; }
  pc = 0x47670f; continue;
 }
 0x47670f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edi.wrapping_mul(1))), 0x3du8); }
  if !cpu.zf { pc = 0x476726; continue; }
  pc = 0x476717; continue;
 }
 0x476717 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x47671f); f_004769d5(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x47672b; continue; }
  pc = 0x476726; continue;
 }
 0x476726 => {
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  pc = 0x4766fe; continue;
 }
 0x47672b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.eax).wrapping_add(cpu.edi.wrapping_mul(1)); cpu.eax = v; }
  pc = 0x476735; continue;
 }
 0x476733 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x476735; continue;
 }
 0x476735 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00476739(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x476739); }
 let mut pc: u32 = 0x476739;
 loop { match pc {
 0x476739 => {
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
  if !cpu.cf { pc = 0x476939; continue; }
  pc = 0x476781; continue;
 }
 0x476781 => {
  { cpu.sub16((cpu.ecx as u16), 0x7fffu16); }
  if !cpu.cf { pc = 0x476939; continue; }
  pc = 0x47678c; continue;
 }
 0x47678c => {
  { cpu.sub16((cpu.edx as u16), 0xbffdu16); }
  if (!cpu.cf && !cpu.zf) { pc = 0x476939; continue; }
  pc = 0x476797; continue;
 }
 0x476797 => {
  { cpu.sub16((cpu.edx as u16), 0x3fbfu16); }
  if (!cpu.cf && !cpu.zf) { pc = 0x4767a2; continue; }
  pc = 0x47679e; continue;
 }
 0x47679e => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x4767dc; continue;
 }
 0x4767a2 => {
  { cpu.and16((cpu.eax as u16), (cpu.eax as u16)); }
  { let v: u32 = 0x7fffffffu32; cpu.edx = v; }
  if !cpu.zf { pc = 0x4767c4; continue; }
  pc = 0x4767ac; continue;
 }
 0x4767ac => {
  { let v: u32 = cpu.inc32(cpu.r32(0x8u32.wrapping_add(cpu.ebp))); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.r32(0x8u32.wrapping_add(cpu.esi)), cpu.edx); }
  if !cpu.zf { pc = 0x4767c4; continue; }
  pc = 0x4767b4; continue;
 }
 0x4767b4 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.esi)), cpu.eax); }
  if !cpu.zf { pc = 0x4767c6; continue; }
  pc = 0x4767bb; continue;
 }
 0x4767bb => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), cpu.eax); }
  if !cpu.zf { pc = 0x4767c6; continue; }
  pc = 0x4767bf; continue;
 }
 0x4767bf => {
  pc = 0x476933; continue;
 }
 0x4767c4 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x4767c6; continue;
 }
 0x4767c6 => {
  { cpu.sub16((cpu.ecx as u16), (cpu.eax as u16)); }
  if !cpu.zf { pc = 0x4767e9; continue; }
  pc = 0x4767cb; continue;
 }
 0x4767cb => {
  { let v: u32 = cpu.inc32(cpu.r32(0x8u32.wrapping_add(cpu.ebp))); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.r32(0x8u32.wrapping_add(cpu.ebx)), cpu.edx); }
  if !cpu.zf { pc = 0x4767e9; continue; }
  pc = 0x4767d3; continue;
 }
 0x4767d3 => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.ebx)), cpu.eax); }
  if !cpu.zf { pc = 0x4767e9; continue; }
  pc = 0x4767d8; continue;
 }
 0x4767d8 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ebx)), cpu.eax); }
  if !cpu.zf { pc = 0x4767e9; continue; }
  pc = 0x4767dc; continue;
 }
 0x4767dc => {
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x476954; continue;
 }
 0x4767e9 => {
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x5u32; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4767f9; continue;
 }
 0x4767f9 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x47684d; continue; }
  pc = 0x476804; continue;
 }
 0x476804 => {
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebx); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x476815; continue;
 }
 0x476815 => {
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
  cpu.push(0x476833); f_00476288(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x476840; continue; }
  pc = 0x47683a; continue;
 }
 0x47683a => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u16 = cpu.inc16(cpu.r16(0x0u32.wrapping_add(cpu.eax))); cpu.w16(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x476840; continue;
 }
 0x476840 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)).wrapping_add(0x2u32); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)).wrapping_sub(0x2u32); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.dec32(cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x476815; continue; }
  pc = 0x47684d; continue;
 }
 0x47684d => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)).wrapping_add(0x2u32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.dec32(cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4767f9; continue; }
  pc = 0x47685d; continue;
 }
 0x47685d => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)).wrapping_add(0xc002u32); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub16(cpu.r16(0x8u32.wrapping_add(cpu.ebp)), 0x0u16); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x476890; continue; }
  pc = 0x47686b; continue;
 }
 0x47686b => {
  { cpu.and8(cpu.r8(0xffffffe7u32.wrapping_add(cpu.ebp)), 0x80u8); }
  if !cpu.zf { pc = 0x476889; continue; }
  pc = 0x476871; continue;
 }
 0x476871 => {
  { let v: u32 = 0xffffffdcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x47687a); f_00476307(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)).wrapping_add(0xffffu32); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub16(cpu.r16(0x8u32.wrapping_add(cpu.ebp)), 0x0u16); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x47686b; continue; }
  pc = 0x476889; continue;
 }
 0x476889 => {
  { cpu.sub16(cpu.r16(0x8u32.wrapping_add(cpu.ebp)), 0x0u16); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4768c9; continue; }
  pc = 0x476890; continue;
 }
 0x476890 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)).wrapping_add(0xffffu32); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub16(cpu.r16(0x8u32.wrapping_add(cpu.ebp)), 0x0u16); }
  if (cpu.sf == cpu.of) { pc = 0x4768c9; continue; }
  pc = 0x47689e; continue;
 }
 0x47689e => {
  { let v: u32 = cpu.r16(0x8u32.wrapping_add(cpu.ebp)) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)).wrapping_add(cpu.eax); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x4768a9; continue;
 }
 0x4768a9 => {
  { cpu.and8(cpu.r8(0xffffffdcu32.wrapping_add(cpu.ebp)), 0x1u8); }
  if cpu.zf { pc = 0x4768b2; continue; }
  pc = 0x4768af; continue;
 }
 0x4768af => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4768b2; continue;
 }
 0x4768b2 => {
  { let v: u32 = 0xffffffdcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4768bb); f_00476335(cpu);
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x4768a9; continue; }
  pc = 0x4768bf; continue;
 }
 0x4768bf => {
  { cpu.sub32(cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x4768c9; continue; }
  pc = 0x4768c5; continue;
 }
 0x4768c5 => {
  { let v: u8 = cpu.r8(0xffffffdcu32.wrapping_add(cpu.ebp)) | 0x1u8; cpu.w8(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4768c9; continue;
 }
 0x4768c9 => {
  { cpu.sub16(cpu.r16(0xffffffdcu32.wrapping_add(cpu.ebp)), 0x8000u16); }
  if (!cpu.cf && !cpu.zf) { pc = 0x4768e0; continue; }
  pc = 0x4768d1; continue;
 }
 0x4768d1 => {
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x1ffffu32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x18000u32); }
  if !cpu.zf { pc = 0x476915; continue; }
  pc = 0x4768e0; continue;
 }
 0x4768e0 => {
  { cpu.sub32(cpu.r32(0xffffffdeu32.wrapping_add(cpu.ebp)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x476912; continue; }
  pc = 0x4768e6; continue;
 }
 0x4768e6 => {
  { let v: u32 = cpu.r32(0xffffffdeu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xffffffdeu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0xffffffe2u32.wrapping_add(cpu.ebp)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x47690d; continue; }
  pc = 0x4768f0; continue;
 }
 0x4768f0 => {
  { let v: u32 = cpu.r32(0xffffffe2u32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xffffffe2u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub16(cpu.r16(0xffffffe6u32.wrapping_add(cpu.ebp)), 0xffffu16); }
  if !cpu.zf { pc = 0x476907; continue; }
  pc = 0x4768fc; continue;
 }
 0x4768fc => {
  { let v: u32 = cpu.inc32(cpu.r32(0x8u32.wrapping_add(cpu.ebp))); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = 0x8000u16; cpu.w16(0xffffffe6u32.wrapping_add(cpu.ebp), v); }
  pc = 0x476915; continue;
 }
 0x476907 => {
  { let v: u16 = cpu.inc16(cpu.r16(0xffffffe6u32.wrapping_add(cpu.ebp))); cpu.w16(0xffffffe6u32.wrapping_add(cpu.ebp), v); }
  pc = 0x476915; continue;
 }
 0x47690d => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffe2u32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffe2u32.wrapping_add(cpu.ebp), v); }
  pc = 0x476915; continue;
 }
 0x476912 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffdeu32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffdeu32.wrapping_add(cpu.ebp), v); }
  pc = 0x476915; continue;
 }
 0x476915 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub16((cpu.eax as u16), 0x7fffu16); }
  if !cpu.cf { pc = 0x476939; continue; }
  pc = 0x47691e; continue;
 }
 0x47691e => {
  { let v: u16 = cpu.r16(0xffffffdeu32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.edi); cpu.eax = v; }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x2u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x6u32.wrapping_add(cpu.esi), v); }
  pc = 0x476933; continue;
 }
 0x476933 => {
  { let v: u16 = (cpu.eax as u16); cpu.w16(0xau32.wrapping_add(cpu.esi), v); }
  pc = 0x476954; continue;
 }
 0x476939 => {
  { let v: u16 = cpu.neg16((cpu.edi as u16)); cpu.edi = (cpu.edi & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.sbb32(cpu.edi, cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)) & 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edi & 0x80000000u32; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x7fff8000u32); cpu.edi = v; }
  { let v: u32 = cpu.and32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), 0x0u32); cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x476954; continue;
 }
 0x476954 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00476959(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x476959); }
 let mut pc: u32 = 0x476959;
 loop { match pc {
 0x476959 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x483268u32; cpu.ebx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.ebx.wrapping_sub(0x60u32); cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), cpu.ecx); }
  if cpu.zf { pc = 0x4769d2; continue; }
  pc = 0x47696f; continue;
 }
 0x47696f => {
  if (cpu.sf == cpu.of) { pc = 0x476981; continue; }
  pc = 0x476971; continue;
 }
 0x476971 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x4833c8u32; cpu.ebx = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx.wrapping_sub(0x60u32); cpu.ebx = v; }
  pc = 0x476981; continue;
 }
 0x476981 => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), cpu.ecx); }
  if !cpu.zf { pc = 0x47698c; continue; }
  pc = 0x476986; continue;
 }
 0x476986 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x47698c; continue;
 }
 0x47698c => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), cpu.ecx); }
  if cpu.zf { pc = 0x4769d2; continue; }
  pc = 0x476991; continue;
 }
 0x476991 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  pc = 0x476993; continue;
 }
 0x476993 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x54u32); cpu.ebx = v; }
  { let v: u32 = cpu.sar32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 3u32); cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax & 0x7u32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.zf { pc = 0x4769cb; continue; }
  pc = 0x4769a4; continue;
 }
 0x4769a4 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(4))), 0x8000u16); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.esi = v; }
  if cpu.cf { pc = 0x4769be; continue; }
  pc = 0x4769b2; continue;
 }
 0x4769b2 => {
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { cpu.movs(4, false); }
  { cpu.movs(4, false); }
  { cpu.movs(4, false); }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff6u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff6u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.esi = v; }
  pc = 0x4769be; continue;
 }
 0x4769be => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4769c7); f_00476739(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x4769cb; continue;
 }
 0x4769cb => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), cpu.ecx); }
  if !cpu.zf { pc = 0x476993; continue; }
  pc = 0x4769d0; continue;
 }
 0x4769d0 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x4769d2; continue;
 }
 0x4769d2 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004769d5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4769d5); }
 let mut pc: u32 = 0x4769d5;
 loop { match pc {
 0x4769d5 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x4769e2; continue; }
  pc = 0x4769de; continue;
 }
 0x4769de => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4769e2 => {
  { let v = cpu.r32(0x48abccu32); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0x48ade4u32); cpu.push(v); }
  cpu.push(0x476a01); f_00476a82(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x1cu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x476a0f; continue; }
  pc = 0x476a08; continue;
 }
 0x476a08 => {
  { let v: u32 = 0x7fffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x476a0f => {
  { let v: u32 = cpu.add32(cpu.eax, 0xfffffffeu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00476a14(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x476a14); }
 let mut pc: u32 = 0x476a14;
 loop { match pc {
 0x476a14 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x48a658u32); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x476a75; continue; }
  pc = 0x476a27; continue;
 }
 0x476a27 => {
  { let v: u32 = cpu.r32(0x479154u32); cpu.ebx = v; }
  pc = 0x476a2d; continue;
 }
 0x476a2d => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x476a39); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { cpu.sub32(cpu.ebp, cpu.edi); }
  if cpu.zf { pc = 0x476a7d; continue; }
  pc = 0x476a3f; continue;
 }
 0x476a3f => {
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x476a45); f_0046c00f(cpu);
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x476a7d; continue; }
  pc = 0x476a4e; continue;
 }
 0x476a4e => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x476a5b); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x476a7d; continue; }
  pc = 0x476a5f; continue;
 }
 0x476a5f => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x476a69); f_00476d2a(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x476a2d; continue; }
  pc = 0x476a75; continue;
 }
 0x476a75 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x476a77; continue;
 }
 0x476a77 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x476a7d => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x476a77; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00476a82(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x476a82); }
 let mut pc: u32 = 0x476a82;
 loop { match pc {
 0x476a82 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x47c470u32; cpu.push(v); }
  { let v = 0x46c83cu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x30u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0x48a994u32), cpu.ebx); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  if !cpu.zf { pc = 0x476af5; continue; }
  pc = 0x476ab5; continue;
 }
 0x476ab5 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x47bdd8u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x4791d0u32); cpu.push(0x476ac6); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x476ad2; continue; }
  pc = 0x476aca; continue;
 }
 0x476aca => {
  { let v: u32 = cpu.edi; cpu.w32(0x48a994u32, v); }
  pc = 0x476af5; continue;
 }
 0x476ad2 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x47bdd4u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x4791d4u32); cpu.push(0x476ae3); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x476ceb; continue; }
  pc = 0x476aeb; continue;
 }
 0x476aeb => {
  { let v: u32 = 0x2u32; cpu.w32(0x48a994u32, v); }
  pc = 0x476af5; continue;
 }
 0x476af5 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x476b0c; continue; }
  pc = 0x476afc; continue;
 }
 0x476afc => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x476b05); f_00476cff(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  pc = 0x476b0c; continue;
 }
 0x476b0c => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.ebp)), cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x476b21; continue; }
  pc = 0x476b11; continue;
 }
 0x476b11 => {
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x476b1c); f_00476cff(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.ebp), v); }
  pc = 0x476b21; continue;
 }
 0x476b21 => {
  { let v: u32 = cpu.r32(0x48a994u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x476b46; continue; }
  pc = 0x476b2b; continue;
 }
 0x476b2b => {
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x4791d4u32); cpu.push(0x476b41); cpu.call(t);
  pc = 0x476ced; continue;
 }
 0x476b46 => {
  { cpu.sub32(cpu.eax, cpu.edi); }
  if !cpu.zf { pc = 0x476ceb; continue; }
  pc = 0x476b4e; continue;
 }
 0x476b4e => {
  { cpu.sub32(cpu.r32(0x20u32.wrapping_add(cpu.ebp)), cpu.ebx); }
  if !cpu.zf { pc = 0x476b5b; continue; }
  pc = 0x476b53; continue;
 }
 0x476b53 => {
  { let v: u32 = cpu.r32(0x48a6f0u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.ebp), v); }
  pc = 0x476b5b; continue;
 }
 0x476b5b => {
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x476b68; continue; }
  pc = 0x476b5f; continue;
 }
 0x476b5f => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.ebp)), cpu.ebx); }
  if !cpu.zf { pc = 0x476c00; continue; }
  pc = 0x476b68; continue;
 }
 0x476b68 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x1cu32.wrapping_add(cpu.ebp))); }
  if !cpu.zf { pc = 0x476b75; continue; }
  pc = 0x476b6d; continue;
 }
 0x476b6d => {
  { let v = 0x2u32; cpu.push(v); }
  pc = 0x476b6f; continue;
 }
 0x476b6f => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x476ced; continue;
 }
 0x476b75 => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.ebp)), cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x476b81; continue; }
  pc = 0x476b7a; continue;
 }
 0x476b7a => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x476ced; continue;
 }
 0x476b81 => {
  { cpu.sub32(cpu.esi, cpu.edi); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x476bc6; continue; }
  pc = 0x476b85; continue;
 }
 0x476b85 => {
  { let v: u32 = 0xffffffc4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x4791bcu32); cpu.push(0x476b92); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x476ceb; continue; }
  pc = 0x476b9a; continue;
 }
 0x476b9a => {
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x476bca; continue; }
  pc = 0x476b9e; continue;
 }
 0x476b9e => {
  { cpu.sub32(cpu.r32(0xffffffc4u32.wrapping_add(cpu.ebp)), 0x2u32); }
  if cpu.cf { pc = 0x476bc6; continue; }
  pc = 0x476ba4; continue;
 }
 0x476ba4 => {
  { let v: u32 = 0xffffffcau32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0xffffffcau32.wrapping_add(cpu.ebp)), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x476bc6; continue; }
  pc = 0x476bac; continue;
 }
 0x476bac => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x476bc6; continue; }
  pc = 0x476bb3; continue;
 }
 0x476bb3 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), cpu.r8(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.cf { pc = 0x476bc0; continue; }
  pc = 0x476bbc; continue;
 }
 0x476bbc => {
  { cpu.sub8((cpu.ecx as u8), (cpu.edx as u8)); }
  if (cpu.cf || cpu.zf) { pc = 0x476b6d; continue; }
  pc = 0x476bc0; continue;
 }
 0x476bc0 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x476bac; continue; }
  pc = 0x476bc6; continue;
 }
 0x476bc6 => {
  { let v = 0x3u32; cpu.push(v); }
  pc = 0x476b6f; continue;
 }
 0x476bca => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.ebp)), cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x476c00; continue; }
  pc = 0x476bcf; continue;
 }
 0x476bcf => {
  { cpu.sub32(cpu.r32(0xffffffc4u32.wrapping_add(cpu.ebp)), 0x2u32); }
  if cpu.cf { pc = 0x476b7a; continue; }
  pc = 0x476bd5; continue;
 }
 0x476bd5 => {
  { let v: u32 = 0xffffffcau32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0xffffffcau32.wrapping_add(cpu.ebp)), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x476b7a; continue; }
  pc = 0x476bdd; continue;
 }
 0x476bdd => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x476b7a; continue; }
  pc = 0x476be4; continue;
 }
 0x476be4 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), cpu.r8(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.cf { pc = 0x476bf5; continue; }
  pc = 0x476bed; continue;
 }
 0x476bed => {
  { cpu.sub8((cpu.ecx as u8), (cpu.edx as u8)); }
  if (cpu.cf || cpu.zf) { pc = 0x476b6d; continue; }
  pc = 0x476bf5; continue;
 }
 0x476bf5 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x476bdd; continue; }
  pc = 0x476bfb; continue;
 }
 0x476bfb => {
  pc = 0x476b7a; continue;
 }
 0x476c00 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x9u32; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x479184u32); cpu.push(0x476c11); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x476ceb; continue; }
  pc = 0x476c1c; continue;
 }
 0x476c1c => {
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax.wrapping_add(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x3u32); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) & 0xfcu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.push(0x476c2b); f_0046afc0(cpu);
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x476c4f; continue;
 }
 0x476c4f => {
  { cpu.sub32(cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)), cpu.ebx); }
  if cpu.zf { pc = 0x476ceb; continue; }
  pc = 0x476c58; continue;
 }
 0x476c58 => {
  { let v = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.r32(0x479184u32); cpu.esi = v; }
  let t = cpu.esi; cpu.push(0x476c6e); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x476ceb; continue; }
  pc = 0x476c72; continue;
 }
 0x476c72 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x9u32; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.esi; cpu.push(0x476c81); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x476ceb; continue; }
  pc = 0x476c8a; continue;
 }
 0x476c8a => {
  { let v: u32 = cpu.edi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x3u32); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) & 0xfcu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.push(0x476c9a); f_0046afc0(cpu);
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esp; cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x476cba; continue;
 }
 0x476cba => {
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x476ceb; continue; }
  pc = 0x476cbe; continue;
 }
 0x476cbe => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x479184u32); cpu.push(0x476cd1); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x476ceb; continue; }
  pc = 0x476cd5; continue;
 }
 0x476cd5 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x4791d0u32); cpu.push(0x476ce9); cpu.call(t);
  pc = 0x476ced; continue;
 }
 0x476ceb => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x476ced; continue;
 }
 0x476ced => {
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
pub fn f_00476c39(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x476c39); }
 let mut pc: u32 = 0x476c39;
 loop { match pc {
 0x476c39 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00476c3d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x476c3d); }
 let mut pc: u32 = 0x476c3d;
 loop { match pc {
 0x476c3d => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.esp = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.sub32(cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)), cpu.ebx); }
  if cpu.zf { pc = 0x476ceb; continue; }
  pc = 0x476c58; continue;
 }
 0x476c58 => {
  { let v = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.r32(0x479184u32); cpu.esi = v; }
  let t = cpu.esi; cpu.push(0x476c6e); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x476ceb; continue; }
  pc = 0x476c72; continue;
 }
 0x476c72 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x9u32; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.esi; cpu.push(0x476c81); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x476ceb; continue; }
  pc = 0x476c8a; continue;
 }
 0x476c8a => {
  { let v: u32 = cpu.edi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x3u32); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) & 0xfcu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.push(0x476c9a); f_0046afc0(cpu);
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esp; cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x476cba; continue;
 }
 0x476cba => {
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x476ceb; continue; }
  pc = 0x476cbe; continue;
 }
 0x476cbe => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x479184u32); cpu.push(0x476cd1); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x476ceb; continue; }
  pc = 0x476cd5; continue;
 }
 0x476cd5 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x4791d0u32); cpu.push(0x476ce9); cpu.call(t);
  pc = 0x476ced; continue;
 }
 0x476ceb => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x476ced; continue;
 }
 0x476ced => {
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
pub fn f_00476ca8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x476ca8); }
 let mut pc: u32 = 0x476ca8;
 loop { match pc {
 0x476ca8 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00476cac(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x476cac); }
 let mut pc: u32 = 0x476cac;
 loop { match pc {
 0x476cac => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.esp = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x476ceb; continue; }
  pc = 0x476cbe; continue;
 }
 0x476cbe => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x479184u32); cpu.push(0x476cd1); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x476ceb; continue; }
  pc = 0x476cd5; continue;
 }
 0x476cd5 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x4791d0u32); cpu.push(0x476ce9); cpu.call(t);
  pc = 0x476ced; continue;
 }
 0x476ceb => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x476ced; continue;
 }
 0x476ced => {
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
pub fn f_00476cff(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x476cff); }
 let mut pc: u32 = 0x476cff;
 loop { match pc {
 0x476cff => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.edx); cpu.ecx = v; }
  if cpu.zf { pc = 0x476d1c; continue; }
  pc = 0x476d0f; continue;
 }
 0x476d0f => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); }
  if cpu.zf { pc = 0x476d1c; continue; }
  pc = 0x476d14; continue;
 }
 0x476d14 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x476d0f; continue; }
  pc = 0x476d1c; continue;
 }
 0x476d1c => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  if !cpu.zf { pc = 0x476d27; continue; }
  pc = 0x476d22; continue;
 }
 0x476d22 => {
  { let v: u32 = cpu.sub32(cpu.eax, cpu.r32(0x4u32.wrapping_add(cpu.esp))); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x476d27 => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00476d2a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x476d2a); }
 let mut pc: u32 = 0x476d2a;
 loop { match pc {
 0x476d2a => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), cpu.edi); }
  if cpu.zf { pc = 0x476d8e; continue; }
  pc = 0x476d39; continue;
 }
 0x476d39 => {
  { let v = 0x3du32; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x476d43); f_00476f70(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub32(cpu.esi, cpu.edi); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x476d8e; continue; }
  pc = 0x476d4e; continue;
 }
 0x476d4e => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), cpu.esi); }
  if cpu.zf { pc = 0x476d8e; continue; }
  pc = 0x476d53; continue;
 }
 0x476d53 => {
  { let v: u32 = cpu.r32(0x48a650u32); cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub8(cpu.r8(0x1u32.wrapping_add(cpu.esi)), (cpu.ebx as u8)); }
  { let v: u8 = (cpu.zf) as u8; cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { cpu.sub32(cpu.eax, cpu.r32(0x48a654u32)); }
  if !cpu.zf { pc = 0x476d74; continue; }
  pc = 0x476d68; continue;
 }
 0x476d68 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x476d6e); f_00476f09(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x48a650u32, v); }
  pc = 0x476d74; continue;
 }
 0x476d74 => {
  { cpu.sub32(cpu.eax, cpu.edi); }
  if !cpu.zf { pc = 0x476dcc; continue; }
  pc = 0x476d78; continue;
 }
 0x476d78 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), cpu.edi); }
  if cpu.zf { pc = 0x476d96; continue; }
  pc = 0x476d7d; continue;
 }
 0x476d7d => {
  { cpu.sub32(cpu.r32(0x48a658u32), cpu.edi); }
  if cpu.zf { pc = 0x476d96; continue; }
  pc = 0x476d85; continue;
 }
 0x476d85 => {
  cpu.push(0x476d8a); f_00476a14(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x476dcc; continue; }
  pc = 0x476d8e; continue;
 }
 0x476d8e => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x476d91; continue;
 }
 0x476d91 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x476d96 => {
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if !cpu.zf { pc = 0x476eaa; continue; }
  pc = 0x476d9e; continue;
 }
 0x476d9e => {
  { let v = 0x4u32; cpu.push(v); }
  cpu.push(0x476da5); f_0046c00f(cpu);
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x48a650u32, v); }
  if cpu.zf { pc = 0x476d8e; continue; }
  pc = 0x476daf; continue;
 }
 0x476daf => {
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { cpu.sub32(cpu.r32(0x48a658u32), cpu.edi); }
  if !cpu.zf { pc = 0x476dcc; continue; }
  pc = 0x476db9; continue;
 }
 0x476db9 => {
  { let v = 0x4u32; cpu.push(v); }
  cpu.push(0x476dc0); f_0046c00f(cpu);
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x48a658u32, v); }
  if cpu.zf { pc = 0x476d8e; continue; }
  pc = 0x476dca; continue;
 }
 0x476dca => {
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x476dcc; continue;
 }
 0x476dcc => {
  { let v: u32 = cpu.esi.wrapping_sub(cpu.r32(0x8u32.wrapping_add(cpu.ebp))); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x48a650u32); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x476de1); f_00476eb1(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if (cpu.sf != cpu.of) { pc = 0x476e2c; continue; }
  pc = 0x476de9; continue;
 }
 0x476de9 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edi)), 0x0u32); }
  if cpu.zf { pc = 0x476e2c; continue; }
  pc = 0x476dee; continue;
 }
 0x476dee => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x476e24; continue; }
  pc = 0x476df2; continue;
 }
 0x476df2 => {
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.edi = v; }
  cpu.push(0x476dfd); f_0046c09b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x476dfe; continue;
 }
 0x476dfe => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edi)), 0x0u32); }
  if cpu.zf { pc = 0x476e0e; continue; }
  pc = 0x476e03; continue;
 }
 0x476e03 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  pc = 0x476dfe; continue;
 }
 0x476e0e => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x476e1c); f_0046c0e3(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x476e5e; continue; }
  pc = 0x476e22; continue;
 }
 0x476e22 => {
  pc = 0x476e59; continue;
 }
 0x476e24 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.esi.wrapping_mul(4)), v); }
  pc = 0x476e5e; continue;
 }
 0x476e2c => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { pc = 0x476eaa; continue; }
  pc = 0x476e30; continue;
 }
 0x476e30 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.sf == cpu.of) { pc = 0x476e36; continue; }
  pc = 0x476e34; continue;
 }
 0x476e34 => {
  { let v: u32 = cpu.neg32(cpu.esi); cpu.esi = v; }
  pc = 0x476e36; continue;
 }
 0x476e36 => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.esi.wrapping_mul(4)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x476e44); f_0046c0e3(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x476d8e; continue; }
  pc = 0x476e4e; continue;
 }
 0x476e4e => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))) & 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4)), v); }
  pc = 0x476e59; continue;
 }
 0x476e59 => {
  { let v: u32 = cpu.eax; cpu.w32(0x48a650u32, v); }
  pc = 0x476e5e; continue;
 }
 0x476e5e => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x476eaa; continue; }
  pc = 0x476e64; continue;
 }
 0x476e64 => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x476e6c); f_0046d830(cpu);
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x476e74); f_0046c00f(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x476eaa; continue; }
  pc = 0x476e7c; continue;
 }
 0x476e7c => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x476e85); f_00474e60(cpu);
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
  let t = cpu.r32(0x4791ccu32); cpu.push(0x476ea3); cpu.call(t);
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x476ea9); f_0046c09b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x476eaa; continue;
 }
 0x476eaa => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x476d91; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00476eb1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x476eb1); }
 let mut pc: u32 = 0x476eb1;
 loop { match pc {
 0x476eb1 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x48a650u32); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x476eec; continue; }
  pc = 0x476ebf; continue;
 }
 0x476ebf => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  pc = 0x476ec3; continue;
 }
 0x476ec3 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x476ece); f_004769d5(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x476ee2; continue; }
  pc = 0x476ed5; continue;
 }
 0x476ed5 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edi.wrapping_mul(1))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0x3du8); }
  if cpu.zf { pc = 0x476efc; continue; }
  pc = 0x476ede; continue;
 }
 0x476ede => {
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x476efc; continue; }
  pc = 0x476ee2; continue;
 }
 0x476ee2 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x476ec3; continue; }
  pc = 0x476eec; continue;
 }
 0x476eec => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.r32(0x48a650u32)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 2u32); cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  pc = 0x476ef9; continue;
 }
 0x476ef9 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x476efc => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.r32(0x48a650u32)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 2u32); cpu.eax = v; }
  pc = 0x476ef9; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00476f09(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x476f09); }
 let mut pc: u32 = 0x476f09;
 loop { match pc {
 0x476f09 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { pc = 0x476f18; continue; }
  pc = 0x476f14; continue;
 }
 0x476f14 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x476f18 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edi)), 0x0u32); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.edi); cpu.eax = v; }
  if cpu.zf { pc = 0x476f2a; continue; }
  pc = 0x476f20; continue;
 }
 0x476f20 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x476f20; continue; }
  pc = 0x476f2a; continue;
 }
 0x476f2a => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x476f3a); f_0046c00f(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = cpu.esi; cpu.ebp = v; }
  if !cpu.zf { pc = 0x476f4b; continue; }
  pc = 0x476f43; continue;
 }
 0x476f43 => {
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x476f4a); f_0046c568(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x476f4b; continue;
 }
 0x476f4b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ebx = v; }
  pc = 0x476f4f; continue;
 }
 0x476f4f => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x476f66; continue; }
  pc = 0x476f53; continue;
 }
 0x476f53 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ebx.wrapping_add(0x4u32); cpu.ebx = v; }
  cpu.push(0x476f5c); f_00477007(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  pc = 0x476f4f; continue;
 }
 0x476f66 => {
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
pub fn f_00476f70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x476f70); }
 let mut pc: u32 = 0x476f70;
 loop { match pc {
 0x476f70 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { cpu.sub32(cpu.r32(0x48abdcu32), 0x0u32); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  if !cpu.zf { pc = 0x476f8d; continue; }
  pc = 0x476f7e; continue;
 }
 0x476f7e => {
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x476f89); f_004738b0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x477003; continue;
 }
 0x476f8d => {
  { let v = 0x19u32; cpu.push(v); }
  cpu.push(0x476f94); f_0046eb88(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x476f98; continue;
 }
 0x476f98 => {
  { let v: u16 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) as u16; cpu.ebx = (cpu.ebx & 0xffff0000) | v as u32; }
  { cpu.and16((cpu.ebx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x476feb; continue; }
  pc = 0x476fa1; continue;
 }
 0x476fa1 => {
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { cpu.and8(cpu.r8(0x48ace1u32.wrapping_add(cpu.eax)), 0x4u8); }
  if cpu.zf { pc = 0x476fc7; continue; }
  pc = 0x476fad; continue;
 }
 0x476fad => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x476fd2; continue; }
  pc = 0x476fb5; continue;
 }
 0x476fb5 => {
  { let v: u32 = (cpu.ebx as u16) as u32; cpu.ecx = v; }
  { let v: u32 = (cpu.eax as u8) as u32; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 8u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx | cpu.eax; cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), cpu.ecx); }
  if cpu.zf { pc = 0x476fde; continue; }
  pc = 0x476fc5; continue;
 }
 0x476fc5 => {
  pc = 0x476fcf; continue;
 }
 0x476fc7 => {
  { let v: u32 = (cpu.ebx as u16) as u32; cpu.eax = v; }
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), cpu.eax); }
  if cpu.zf { pc = 0x476feb; continue; }
  pc = 0x476fcf; continue;
 }
 0x476fcf => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x476f98; continue;
 }
 0x476fd2 => {
  { let v = 0x19u32; cpu.push(v); }
  cpu.push(0x476fd9); f_0046ebe9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x477003; continue;
 }
 0x476fde => {
  { let v = 0x19u32; cpu.push(v); }
  cpu.push(0x476fe5); f_0046ebe9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.esi); cpu.eax = v; }
  pc = 0x477003; continue;
 }
 0x476feb => {
  { let v = 0x19u32; cpu.push(v); }
  cpu.push(0x476ff2); f_0046ebe9(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = (cpu.ebx as u16) as u32; cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = !cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, cpu.esi); cpu.eax = v; }
  pc = 0x477003; continue;
 }
 0x477003 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477007(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477007); }
 let mut pc: u32 = 0x477007;
 loop { match pc {
 0x477007 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x47702e; continue; }
  pc = 0x477010; continue;
 }
 0x477010 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x477016); f_0046d830(cpu);
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x47701d); f_0046c00f(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x47702e; continue; }
  pc = 0x477023; continue;
 }
 0x477023 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x47702a); f_00474e60(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x47702e => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477040(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477040); }
 let mut pc: u32 = 0x477040;
 loop { match pc {
 0x477040 => {
  pc = cpu.r32(0x47917cu32); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477050(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477050); }
 let mut pc: u32 = 0x477050;
 loop { match pc {
 0x477050 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xcu32); cpu.ecx = v; }
  f_0041f5f0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0047705b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x47705b); }
 let mut pc: u32 = 0x47705b;
 loop { match pc {
 0x47705b => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x18u32); cpu.ecx = v; }
  f_0041f5f0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477066(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477066); }
 let mut pc: u32 = 0x477066;
 loop { match pc {
 0x401a60 => {
  { let v = 0x41f5f0u32; cpu.push(v); }
  { let v = 0x13u32; cpu.push(v); }
  { let v = 0xcu32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x401a6f); f_00469bf0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x477066 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x3e4u32); cpu.ecx = v; }
  pc = 0x401a60; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477074(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477074); }
 let mut pc: u32 = 0x477074;
 loop { match pc {
 0x477074 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x8u32); cpu.ecx = v; }
  f_0041f5f0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0047707f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x47707f); }
 let mut pc: u32 = 0x47707f;
 loop { match pc {
 0x47707f => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x14u32); cpu.ecx = v; }
  f_0041f5f0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0047708a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x47708a); }
 let mut pc: u32 = 0x47708a;
 loop { match pc {
 0x469d5f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469d85); f_0046e13b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x47708a => {
  { let v: u32 = 0x47c668u32; cpu.eax = v; }
  pc = 0x469d5f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004770a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4770a0); }
 let mut pc: u32 = 0x4770a0;
 loop { match pc {
 0x4770a0 => {
  { let v: u32 = 0xfffffc70u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffc6cu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x4770b3); f_004042b0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004770b7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4770b7); }
 let mut pc: u32 = 0x4770b7;
 loop { match pc {
 0x4770b7 => {
  { let v: u32 = 0xfffffc70u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffc6cu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x4770ca); f_004042b0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004770ce(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4770ce); }
 let mut pc: u32 = 0x4770ce;
 loop { match pc {
 0x4042c0 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x29cu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x2a0u32.wrapping_add(cpu.eax), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4770ce => {
  { let v: u32 = 0xfffffc60u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x4042c0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004770d9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4770d9); }
 let mut pc: u32 = 0x4770d9;
 loop { match pc {
 0x4042c0 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x29cu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x2a0u32.wrapping_add(cpu.eax), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4770d9 => {
  { let v: u32 = 0xfffffc60u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x4042c0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004770e4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4770e4); }
 let mut pc: u32 = 0x4770e4;
 loop { match pc {
 0x469d5f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469d85); f_0046e13b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4770e4 => {
  { let v: u32 = 0x47c6b0u32; cpu.eax = v; }
  pc = 0x469d5f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004770f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4770f0); }
 let mut pc: u32 = 0x4770f0;
 loop { match pc {
 0x4770f0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xcu32); cpu.ecx = v; }
  f_0041f5f0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004770fb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4770fb); }
 let mut pc: u32 = 0x4770fb;
 loop { match pc {
 0x4770fb => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x18u32); cpu.ecx = v; }
  f_0041f5f0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477106(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477106); }
 let mut pc: u32 = 0x477106;
 loop { match pc {
 0x469d5f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469d85); f_0046e13b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x477106 => {
  { let v: u32 = 0x47c6f0u32; cpu.eax = v; }
  pc = 0x469d5f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477110(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477110); }
 let mut pc: u32 = 0x477110;
 loop { match pc {
 0x477110 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x477119); f_0046a161(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0047711b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x47711b); }
 let mut pc: u32 = 0x47711b;
 loop { match pc {
 0x47711b => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x477124); f_0046a161(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477126(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477126); }
 let mut pc: u32 = 0x477126;
 loop { match pc {
 0x469d5f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469d85); f_0046e13b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x477126 => {
  { let v: u32 = 0x47c720u32; cpu.eax = v; }
  pc = 0x469d5f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477130(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477130); }
 let mut pc: u32 = 0x477130;
 loop { match pc {
 0x477130 => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0041f5f0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477138(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477138); }
 let mut pc: u32 = 0x477138;
 loop { match pc {
 0x477138 => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xcu32); cpu.ecx = v; }
  f_0041f5f0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477143(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477143); }
 let mut pc: u32 = 0x477143;
 loop { match pc {
 0x469d5f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469d85); f_0046e13b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x477143 => {
  { let v: u32 = 0x47c750u32; cpu.eax = v; }
  pc = 0x469d5f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477150(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477150); }
 let mut pc: u32 = 0x477150;
 loop { match pc {
 0x477150 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x477159); f_0046a161(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0047715b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x47715b); }
 let mut pc: u32 = 0x47715b;
 loop { match pc {
 0x469d5f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469d85); f_0046e13b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x47715b => {
  { let v: u32 = 0x47c780u32; cpu.eax = v; }
  pc = 0x469d5f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477170(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477170); }
 let mut pc: u32 = 0x477170;
 loop { match pc {
 0x477170 => {
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0041f5f0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477178(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477178); }
 let mut pc: u32 = 0x477178;
 loop { match pc {
 0x469d5f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469d85); f_0046e13b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x477178 => {
  { let v: u32 = 0x47c7a8u32; cpu.eax = v; }
  pc = 0x469d5f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477190(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477190); }
 let mut pc: u32 = 0x477190;
 loop { match pc {
 0x477190 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x30u32); cpu.ecx = v; }
  f_0041f5f0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0047719b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x47719b); }
 let mut pc: u32 = 0x47719b;
 loop { match pc {
 0x47719b => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xcu32); cpu.ecx = v; }
  f_0041f5f0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004771a6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4771a6); }
 let mut pc: u32 = 0x4771a6;
 loop { match pc {
 0x4771a6 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x3cu32); cpu.ecx = v; }
  f_0040a4e0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004771b1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4771b1); }
 let mut pc: u32 = 0x4771b1;
 loop { match pc {
 0x4771b1 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0041f5f0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004771b9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4771b9); }
 let mut pc: u32 = 0x4771b9;
 loop { match pc {
 0x4771b9 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xcu32); cpu.ecx = v; }
  f_0041f5f0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004771c4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4771c4); }
 let mut pc: u32 = 0x4771c4;
 loop { match pc {
 0x4771c4 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x60u32); cpu.ecx = v; }
  f_0040a5a0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004771cf(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4771cf); }
 let mut pc: u32 = 0x4771cf;
 loop { match pc {
 0x4771cf => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0041f5f0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004771d7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4771d7); }
 let mut pc: u32 = 0x4771d7;
 loop { match pc {
 0x4771d7 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x78u32); cpu.ecx = v; }
  f_0040a5a0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004771e2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4771e2); }
 let mut pc: u32 = 0x4771e2;
 loop { match pc {
 0x4771e2 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x1e4u32); cpu.ecx = v; }
  f_0041f5f0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004771f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4771f0); }
 let mut pc: u32 = 0x4771f0;
 loop { match pc {
 0x4771f0 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x1f0u32); cpu.ecx = v; }
  f_0041f5f0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004771fe(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4771fe); }
 let mut pc: u32 = 0x4771fe;
 loop { match pc {
 0x4771fe => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x1fcu32); cpu.ecx = v; }
  f_0041f5f0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0047720c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x47720c); }
 let mut pc: u32 = 0x47720c;
 loop { match pc {
 0x47720c => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x220u32); cpu.ecx = v; }
  f_0041f5f0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0047721a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x47721a); }
 let mut pc: u32 = 0x47721a;
 loop { match pc {
 0x47721a => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x22cu32); cpu.ecx = v; }
  f_0041f5f0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477228(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477228); }
 let mut pc: u32 = 0x477228;
 loop { match pc {
 0x477228 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x238u32); cpu.ecx = v; }
  f_0041f5f0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477236(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477236); }
 let mut pc: u32 = 0x477236;
 loop { match pc {
 0x477236 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x244u32); cpu.ecx = v; }
  f_0041f5f0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477244(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477244); }
 let mut pc: u32 = 0x477244;
 loop { match pc {
 0x477244 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x250u32); cpu.ecx = v; }
  f_0041f5f0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477252(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477252); }
 let mut pc: u32 = 0x477252;
 loop { match pc {
 0x477252 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x280u32); cpu.ecx = v; }
  f_0041f5f0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477260(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477260); }
 let mut pc: u32 = 0x477260;
 loop { match pc {
 0x477260 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x28cu32); cpu.ecx = v; }
  f_0041f5f0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0047726e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x47726e); }
 let mut pc: u32 = 0x47726e;
 loop { match pc {
 0x47726e => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x477277); f_0046a161(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477279(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477279); }
 let mut pc: u32 = 0x477279;
 loop { match pc {
 0x477279 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x477282); f_0046a161(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477284(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477284); }
 let mut pc: u32 = 0x477284;
 loop { match pc {
 0x469d5f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469d85); f_0046e13b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x477284 => {
  { let v: u32 = 0x47c7d0u32; cpu.eax = v; }
  pc = 0x469d5f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477290(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477290); }
 let mut pc: u32 = 0x477290;
 loop { match pc {
 0x477290 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x30u32); cpu.ecx = v; }
  f_0041f5f0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0047729b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x47729b); }
 let mut pc: u32 = 0x47729b;
 loop { match pc {
 0x47729b => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x3cu32); cpu.ecx = v; }
  f_0040a4e0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004772a6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4772a6); }
 let mut pc: u32 = 0x4772a6;
 loop { match pc {
 0x4772a6 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x60u32); cpu.ecx = v; }
  f_0040a5a0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004772b1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4772b1); }
 let mut pc: u32 = 0x4772b1;
 loop { match pc {
 0x4772b1 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x78u32); cpu.ecx = v; }
  f_0040a5a0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004772bc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4772bc); }
 let mut pc: u32 = 0x4772bc;
 loop { match pc {
 0x4772bc => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x1e4u32); cpu.ecx = v; }
  f_0041f5f0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004772ca(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4772ca); }
 let mut pc: u32 = 0x4772ca;
 loop { match pc {
 0x4772ca => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x1f0u32); cpu.ecx = v; }
  f_0041f5f0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004772d8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4772d8); }
 let mut pc: u32 = 0x4772d8;
 loop { match pc {
 0x4772d8 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x1fcu32); cpu.ecx = v; }
  f_0041f5f0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004772e6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4772e6); }
 let mut pc: u32 = 0x4772e6;
 loop { match pc {
 0x4772e6 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x220u32); cpu.ecx = v; }
  f_0041f5f0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004772f4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4772f4); }
 let mut pc: u32 = 0x4772f4;
 loop { match pc {
 0x4772f4 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x22cu32); cpu.ecx = v; }
  f_0041f5f0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477302(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477302); }
 let mut pc: u32 = 0x477302;
 loop { match pc {
 0x477302 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x238u32); cpu.ecx = v; }
  f_0041f5f0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477310(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477310); }
 let mut pc: u32 = 0x477310;
 loop { match pc {
 0x477310 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x244u32); cpu.ecx = v; }
  f_0041f5f0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0047731e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x47731e); }
 let mut pc: u32 = 0x47731e;
 loop { match pc {
 0x47731e => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x250u32); cpu.ecx = v; }
  f_0041f5f0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0047732c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x47732c); }
 let mut pc: u32 = 0x47732c;
 loop { match pc {
 0x47732c => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x280u32); cpu.ecx = v; }
  f_0041f5f0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0047733a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x47733a); }
 let mut pc: u32 = 0x47733a;
 loop { match pc {
 0x47733a => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x28cu32); cpu.ecx = v; }
  f_0041f5f0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477348(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477348); }
 let mut pc: u32 = 0x477348;
 loop { match pc {
 0x469d5f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469d85); f_0046e13b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x477348 => {
  { let v: u32 = 0x47c890u32; cpu.eax = v; }
  pc = 0x469d5f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477360(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477360); }
 let mut pc: u32 = 0x477360;
 loop { match pc {
 0x477360 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x477369); f_0046a161(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0047736b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x47736b); }
 let mut pc: u32 = 0x47736b;
 loop { match pc {
 0x469d5f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469d85); f_0046e13b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x47736b => {
  { let v: u32 = 0x47c920u32; cpu.eax = v; }
  pc = 0x469d5f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477380(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477380); }
 let mut pc: u32 = 0x477380;
 loop { match pc {
 0x477380 => {
  { let v: u32 = 0xfffff9b8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_00461a00(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0047738b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x47738b); }
 let mut pc: u32 = 0x47738b;
 loop { match pc {
 0x40bc80 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x404u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x40bc9e; continue; }
  pc = 0x40bc8d; continue;
 }
 0x40bc8d => {
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x47905cu32); cpu.push(0x40bc94); cpu.call(t);
  { let v: u32 = 0x0u32; cpu.w32(0x404u32.wrapping_add(cpu.esi), v); }
  pc = 0x40bc9e; continue;
 }
 0x40bc9e => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x47738b => {
  { let v: u32 = 0xfffffbecu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x40bc80; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477396(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477396); }
 let mut pc: u32 = 0x477396;
 loop { match pc {
 0x469d5f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469d85); f_0046e13b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x477396 => {
  { let v: u32 = 0x47c948u32; cpu.eax = v; }
  pc = 0x469d5f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004773a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4773a0); }
 let mut pc: u32 = 0x4773a0;
 loop { match pc {
 0x4773a0 => {
  { let v: u32 = 0xfffffcc4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_00461a00(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004773ab(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4773ab); }
 let mut pc: u32 = 0x4773ab;
 loop { match pc {
 0x469d5f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469d85); f_0046e13b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4773ab => {
  { let v: u32 = 0x47c978u32; cpu.eax = v; }
  pc = 0x469d5f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004773c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4773c0); }
 let mut pc: u32 = 0x4773c0;
 loop { match pc {
 0x4773c0 => {
  { let v: u32 = 0xfffffabcu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_00461a00(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004773cb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4773cb); }
 let mut pc: u32 = 0x4773cb;
 loop { match pc {
 0x40bc80 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x404u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x40bc9e; continue; }
  pc = 0x40bc8d; continue;
 }
 0x40bc8d => {
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x47905cu32); cpu.push(0x40bc94); cpu.call(t);
  { let v: u32 = 0x0u32; cpu.w32(0x404u32.wrapping_add(cpu.esi), v); }
  pc = 0x40bc9e; continue;
 }
 0x40bc9e => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4773cb => {
  { let v: u32 = 0xfffffbecu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x40bc80; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004773d6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4773d6); }
 let mut pc: u32 = 0x4773d6;
 loop { match pc {
 0x469d5f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469d85); f_0046e13b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4773d6 => {
  { let v: u32 = 0x47c9a0u32; cpu.eax = v; }
  pc = 0x469d5f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004773e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4773e0); }
 let mut pc: u32 = 0x4773e0;
 loop { match pc {
 0x4773e0 => {
  { let v: u32 = 0xfffffbc4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_00461a00(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004773eb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4773eb); }
 let mut pc: u32 = 0x4773eb;
 loop { match pc {
 0x469d5f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469d85); f_0046e13b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4773eb => {
  { let v: u32 = 0x47c9d0u32; cpu.eax = v; }
  pc = 0x469d5f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477400(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477400); }
 let mut pc: u32 = 0x477400;
 loop { match pc {
 0x477400 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x47740d); f_004042b0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477411(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477411); }
 let mut pc: u32 = 0x477411;
 loop { match pc {
 0x469d5f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469d85); f_0046e13b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x477411 => {
  { let v: u32 = 0x47c9f8u32; cpu.eax = v; }
  pc = 0x469d5f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477420(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477420); }
 let mut pc: u32 = 0x477420;
 loop { match pc {
 0x4042c0 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x29cu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x2a0u32.wrapping_add(cpu.eax), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x477420 => {
  { let v: u32 = 0xfffffc64u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x4042c0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0047742b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x47742b); }
 let mut pc: u32 = 0x47742b;
 loop { match pc {
 0x469d5f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469d85); f_0046e13b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x47742b => {
  { let v: u32 = 0x47ca20u32; cpu.eax = v; }
  pc = 0x469d5f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477440(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477440); }
 let mut pc: u32 = 0x477440;
 loop { match pc {
 0x4042c0 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x29cu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x2a0u32.wrapping_add(cpu.eax), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x477440 => {
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x4042c0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477448(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477448); }
 let mut pc: u32 = 0x477448;
 loop { match pc {
 0x469d5f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469d85); f_0046e13b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x477448 => {
  { let v: u32 = 0x47ca48u32; cpu.eax = v; }
  pc = 0x469d5f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477460(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477460); }
 let mut pc: u32 = 0x477460;
 loop { match pc {
 0x477460 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x47746d); f_004042b0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477471(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477471); }
 let mut pc: u32 = 0x477471;
 loop { match pc {
 0x477471 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x47747e); f_004042b0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477482(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477482); }
 let mut pc: u32 = 0x477482;
 loop { match pc {
 0x469d5f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469d85); f_0046e13b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x477482 => {
  { let v: u32 = 0x47ca70u32; cpu.eax = v; }
  pc = 0x469d5f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477490(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477490); }
 let mut pc: u32 = 0x477490;
 loop { match pc {
 0x4042c0 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x29cu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x2a0u32.wrapping_add(cpu.eax), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x477490 => {
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x4042c0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477498(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477498); }
 let mut pc: u32 = 0x477498;
 loop { match pc {
 0x469d5f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469d85); f_0046e13b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x477498 => {
  { let v: u32 = 0x47caa0u32; cpu.eax = v; }
  pc = 0x469d5f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004774b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4774b0); }
 let mut pc: u32 = 0x4774b0;
 loop { match pc {
 0x411b20 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), cpu.ebx); }
  if cpu.zf { pc = 0x411b70; continue; }
  pc = 0x411b2a; continue;
 }
 0x411b2a => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x411b46; continue; }
  pc = 0x411b34; continue;
 }
 0x411b34 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edi.wrapping_mul(8)); cpu.ecx = v; }
  cpu.push(0x411b3e); f_00411360(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x411b34; continue; }
  pc = 0x411b46; continue;
 }
 0x411b46 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4791e4u32); cpu.edi = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x411b51); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4791e8u32); cpu.push(0x411b58); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x411b5d); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4791e0u32); cpu.push(0x411b64); cpu.call(t);
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x411b70 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4774b0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0xcu32); cpu.ecx = v; }
  pc = 0x411b20; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004774bb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4774bb); }
 let mut pc: u32 = 0x4774bb;
 loop { match pc {
 0x469d5f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469d85); f_0046e13b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4774bb => {
  { let v: u32 = 0x47cac8u32; cpu.eax = v; }
  pc = 0x469d5f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004774d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4774d0); }
 let mut pc: u32 = 0x4774d0;
 loop { match pc {
 0x411b20 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), cpu.ebx); }
  if cpu.zf { pc = 0x411b70; continue; }
  pc = 0x411b2a; continue;
 }
 0x411b2a => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x411b46; continue; }
  pc = 0x411b34; continue;
 }
 0x411b34 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edi.wrapping_mul(8)); cpu.ecx = v; }
  cpu.push(0x411b3e); f_00411360(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x411b34; continue; }
  pc = 0x411b46; continue;
 }
 0x411b46 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4791e4u32); cpu.edi = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x411b51); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4791e8u32); cpu.push(0x411b58); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x411b5d); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4791e0u32); cpu.push(0x411b64); cpu.call(t);
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x411b70 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4774d0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0xcu32); cpu.ecx = v; }
  pc = 0x411b20; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004774db(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4774db); }
 let mut pc: u32 = 0x4774db;
 loop { match pc {
 0x469d5f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469d85); f_0046e13b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4774db => {
  { let v: u32 = 0x47caf0u32; cpu.eax = v; }
  pc = 0x469d5f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004774f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4774f0); }
 let mut pc: u32 = 0x4774f0;
 loop { match pc {
 0x4774f0 => {
  { let v: u32 = cpu.r32(0xffffff6cu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4774fc); f_0046a161(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004774fe(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4774fe); }
 let mut pc: u32 = 0x4774fe;
 loop { match pc {
 0x469d5f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469d85); f_0046e13b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4774fe => {
  { let v: u32 = 0x47cb18u32; cpu.eax = v; }
  pc = 0x469d5f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477510(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477510); }
 let mut pc: u32 = 0x477510;
 loop { match pc {
 0x477510 => {
  { let v: u32 = 0xffffffa8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0043bb60(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477518(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477518); }
 let mut pc: u32 = 0x477518;
 loop { match pc {
 0x477518 => {
  { let v: u32 = cpu.r32(0xffffff70u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x477524); f_0046a161(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477526(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477526); }
 let mut pc: u32 = 0x477526;
 loop { match pc {
 0x477526 => {
  { let v: u32 = cpu.r32(0xffffff70u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x477532); f_0046a161(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477534(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477534); }
 let mut pc: u32 = 0x477534;
 loop { match pc {
 0x469d5f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469d85); f_0046e13b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x477534 => {
  { let v: u32 = 0x47cb40u32; cpu.eax = v; }
  pc = 0x469d5f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477540(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477540); }
 let mut pc: u32 = 0x477540;
 loop { match pc {
 0x477540 => {
  { let v: u32 = 0xfffff870u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0043cbd0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0047754b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x47754b); }
 let mut pc: u32 = 0x47754b;
 loop { match pc {
 0x47754b => {
  { let v: u32 = cpu.r32(0xfffff858u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x477557); f_0046a161(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477559(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477559); }
 let mut pc: u32 = 0x477559;
 loop { match pc {
 0x477559 => {
  { let v: u32 = cpu.r32(0xfffff858u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x477565); f_0046a161(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477567(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477567); }
 let mut pc: u32 = 0x477567;
 loop { match pc {
 0x469d5f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469d85); f_0046e13b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x477567 => {
  { let v: u32 = 0x47cb78u32; cpu.eax = v; }
  pc = 0x469d5f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477580(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477580); }
 let mut pc: u32 = 0x477580;
 loop { match pc {
 0x477580 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x477589); f_0046a161(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0047758b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x47758b); }
 let mut pc: u32 = 0x47758b;
 loop { match pc {
 0x469d5f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469d85); f_0046e13b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x47758b => {
  { let v: u32 = 0x47cbb0u32; cpu.eax = v; }
  pc = 0x469d5f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004775a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4775a0); }
 let mut pc: u32 = 0x4775a0;
 loop { match pc {
 0x4775a0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x14u32); cpu.ecx = v; }
  f_0041f5f0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004775ab(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4775ab); }
 let mut pc: u32 = 0x4775ab;
 loop { match pc {
 0x469d5f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469d85); f_0046e13b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4775ab => {
  { let v: u32 = 0x47cbd8u32; cpu.eax = v; }
  pc = 0x469d5f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004775c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4775c0); }
 let mut pc: u32 = 0x4775c0;
 loop { match pc {
 0x4775c0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_004247c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004775c8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4775c8); }
 let mut pc: u32 = 0x4775c8;
 loop { match pc {
 0x4775c8 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x78u32); cpu.ecx = v; }
  f_0041f5f0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004775d3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4775d3); }
 let mut pc: u32 = 0x4775d3;
 loop { match pc {
 0x419910 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), cpu.ebp); }
  if cpu.zf { pc = 0x419968; continue; }
  pc = 0x41991a; continue;
 }
 0x41991a => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41993e; continue; }
  pc = 0x419924; continue;
 }
 0x419924 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x419927; continue;
 }
 0x419927 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  cpu.push(0x419932); f_00419be0(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0xcu32); cpu.ebx = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x419927; continue; }
  pc = 0x41993d; continue;
 }
 0x41993d => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x41993e; continue;
 }
 0x41993e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4791e4u32); cpu.edi = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x419949); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4791e8u32); cpu.push(0x419950); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x419955); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4791e0u32); cpu.push(0x41995c); cpu.call(t);
  { let v: u32 = cpu.ebp; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x419968 => {
  { let v: u32 = cpu.ebp; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4775d3 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x84u32); cpu.ecx = v; }
  pc = 0x419910; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004775e1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4775e1); }
 let mut pc: u32 = 0x4775e1;
 loop { match pc {
 0x419980 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), cpu.ebp); }
  if cpu.zf { pc = 0x4199d8; continue; }
  pc = 0x41998a; continue;
 }
 0x41998a => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4199ae; continue; }
  pc = 0x419994; continue;
 }
 0x419994 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x419997; continue;
 }
 0x419997 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  cpu.push(0x4199a2); f_004075c0(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x10u32); cpu.ebx = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x419997; continue; }
  pc = 0x4199ad; continue;
 }
 0x4199ad => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x4199ae; continue;
 }
 0x4199ae => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4791e4u32); cpu.edi = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4199b9); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4791e8u32); cpu.push(0x4199c0); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4199c5); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4791e0u32); cpu.push(0x4199cc); cpu.call(t);
  { let v: u32 = cpu.ebp; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4199d8 => {
  { let v: u32 = cpu.ebp; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4775e1 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x90u32); cpu.ecx = v; }
  pc = 0x419980; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004775ef(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4775ef); }
 let mut pc: u32 = 0x4775ef;
 loop { match pc {
 0x4199f0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), cpu.ebp); }
  if cpu.zf { pc = 0x419a48; continue; }
  pc = 0x4199fa; continue;
 }
 0x4199fa => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x419a1e; continue; }
  pc = 0x419a04; continue;
 }
 0x419a04 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x419a07; continue;
 }
 0x419a07 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  cpu.push(0x419a12); f_0041f5f0(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0xcu32); cpu.ebx = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x419a07; continue; }
  pc = 0x419a1d; continue;
 }
 0x419a1d => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x419a1e; continue;
 }
 0x419a1e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4791e4u32); cpu.edi = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x419a29); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4791e8u32); cpu.push(0x419a30); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x419a35); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4791e0u32); cpu.push(0x419a3c); cpu.call(t);
  { let v: u32 = cpu.ebp; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x419a48 => {
  { let v: u32 = cpu.ebp; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4775ef => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x9cu32); cpu.ecx = v; }
  pc = 0x4199f0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004775fd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4775fd); }
 let mut pc: u32 = 0x4775fd;
 loop { match pc {
 0x419a60 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), cpu.ebp); }
  if cpu.zf { pc = 0x419ab8; continue; }
  pc = 0x419a6a; continue;
 }
 0x419a6a => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x419a8e; continue; }
  pc = 0x419a74; continue;
 }
 0x419a74 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x419a77; continue;
 }
 0x419a77 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  cpu.push(0x419a82); f_00419c90(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x1cu32); cpu.ebx = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x419a77; continue; }
  pc = 0x419a8d; continue;
 }
 0x419a8d => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x419a8e; continue;
 }
 0x419a8e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4791e4u32); cpu.edi = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x419a99); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4791e8u32); cpu.push(0x419aa0); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x419aa5); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4791e0u32); cpu.push(0x419aac); cpu.call(t);
  { let v: u32 = cpu.ebp; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x419ab8 => {
  { let v: u32 = cpu.ebp; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4775fd => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0xa8u32); cpu.ecx = v; }
  pc = 0x419a60; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0047760b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x47760b); }
 let mut pc: u32 = 0x47760b;
 loop { match pc {
 0x469d5f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469d85); f_0046e13b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x47760b => {
  { let v: u32 = 0x47cc00u32; cpu.eax = v; }
  pc = 0x469d5f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477620(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477620); }
 let mut pc: u32 = 0x477620;
 loop { match pc {
 0x477620 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_004247c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477628(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477628); }
 let mut pc: u32 = 0x477628;
 loop { match pc {
 0x477628 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x78u32); cpu.ecx = v; }
  f_0041f5f0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477633(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477633); }
 let mut pc: u32 = 0x477633;
 loop { match pc {
 0x419910 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), cpu.ebp); }
  if cpu.zf { pc = 0x419968; continue; }
  pc = 0x41991a; continue;
 }
 0x41991a => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41993e; continue; }
  pc = 0x419924; continue;
 }
 0x419924 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x419927; continue;
 }
 0x419927 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  cpu.push(0x419932); f_00419be0(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0xcu32); cpu.ebx = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x419927; continue; }
  pc = 0x41993d; continue;
 }
 0x41993d => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x41993e; continue;
 }
 0x41993e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4791e4u32); cpu.edi = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x419949); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4791e8u32); cpu.push(0x419950); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x419955); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4791e0u32); cpu.push(0x41995c); cpu.call(t);
  { let v: u32 = cpu.ebp; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x419968 => {
  { let v: u32 = cpu.ebp; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x477633 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x84u32); cpu.ecx = v; }
  pc = 0x419910; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477641(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477641); }
 let mut pc: u32 = 0x477641;
 loop { match pc {
 0x419980 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), cpu.ebp); }
  if cpu.zf { pc = 0x4199d8; continue; }
  pc = 0x41998a; continue;
 }
 0x41998a => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4199ae; continue; }
  pc = 0x419994; continue;
 }
 0x419994 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x419997; continue;
 }
 0x419997 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  cpu.push(0x4199a2); f_004075c0(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x10u32); cpu.ebx = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x419997; continue; }
  pc = 0x4199ad; continue;
 }
 0x4199ad => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x4199ae; continue;
 }
 0x4199ae => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4791e4u32); cpu.edi = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4199b9); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4791e8u32); cpu.push(0x4199c0); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4199c5); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4791e0u32); cpu.push(0x4199cc); cpu.call(t);
  { let v: u32 = cpu.ebp; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4199d8 => {
  { let v: u32 = cpu.ebp; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x477641 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x90u32); cpu.ecx = v; }
  pc = 0x419980; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0047764f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x47764f); }
 let mut pc: u32 = 0x47764f;
 loop { match pc {
 0x4199f0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), cpu.ebp); }
  if cpu.zf { pc = 0x419a48; continue; }
  pc = 0x4199fa; continue;
 }
 0x4199fa => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x419a1e; continue; }
  pc = 0x419a04; continue;
 }
 0x419a04 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x419a07; continue;
 }
 0x419a07 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  cpu.push(0x419a12); f_0041f5f0(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0xcu32); cpu.ebx = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x419a07; continue; }
  pc = 0x419a1d; continue;
 }
 0x419a1d => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x419a1e; continue;
 }
 0x419a1e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4791e4u32); cpu.edi = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x419a29); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4791e8u32); cpu.push(0x419a30); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x419a35); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4791e0u32); cpu.push(0x419a3c); cpu.call(t);
  { let v: u32 = cpu.ebp; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x419a48 => {
  { let v: u32 = cpu.ebp; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x47764f => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x9cu32); cpu.ecx = v; }
  pc = 0x4199f0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0047765d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x47765d); }
 let mut pc: u32 = 0x47765d;
 loop { match pc {
 0x469d5f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469d85); f_0046e13b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x47765d => {
  { let v: u32 = 0x47cc50u32; cpu.eax = v; }
  pc = 0x469d5f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477670(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477670); }
 let mut pc: u32 = 0x477670;
 loop { match pc {
 0x477670 => {
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0041f5f0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477678(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477678); }
 let mut pc: u32 = 0x477678;
 loop { match pc {
 0x469d5f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469d85); f_0046e13b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x477678 => {
  { let v: u32 = 0x47cc98u32; cpu.eax = v; }
  pc = 0x469d5f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477690(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477690); }
 let mut pc: u32 = 0x477690;
 loop { match pc {
 0x477690 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x108u32); cpu.ecx = v; }
  f_0041f5f0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0047769e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x47769e); }
 let mut pc: u32 = 0x47769e;
 loop { match pc {
 0x469d5f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469d85); f_0046e13b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x47769e => {
  { let v: u32 = 0x47ccc0u32; cpu.eax = v; }
  pc = 0x469d5f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004776b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4776b0); }
 let mut pc: u32 = 0x4776b0;
 loop { match pc {
 0x4776b0 => {
  { let v: u32 = cpu.r32(0xfffffef0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4776bc); f_0046a161(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004776be(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4776be); }
 let mut pc: u32 = 0x4776be;
 loop { match pc {
 0x469d5f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469d85); f_0046e13b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4776be => {
  { let v: u32 = 0x47cce8u32; cpu.eax = v; }
  pc = 0x469d5f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004776d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4776d0); }
 let mut pc: u32 = 0x4776d0;
 loop { match pc {
 0x4776d0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x4u32); cpu.ecx = v; }
  f_0041f5f0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004776db(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4776db); }
 let mut pc: u32 = 0x4776db;
 loop { match pc {
 0x469d5f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469d85); f_0046e13b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4776db => {
  { let v: u32 = 0x47cd10u32; cpu.eax = v; }
  pc = 0x469d5f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004776f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4776f0); }
 let mut pc: u32 = 0x4776f0;
 loop { match pc {
 0x41f5d0 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.ecx); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x41f5db); f_00468a5e(cpu);
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x41f5e2); f_00468934(cpu);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4776f0 => {
  { let v: u32 = 0xfffff88cu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x41f5d0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004776fb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4776fb); }
 let mut pc: u32 = 0x4776fb;
 loop { match pc {
 0x469d5f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469d85); f_0046e13b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4776fb => {
  { let v: u32 = 0x47cd38u32; cpu.eax = v; }
  pc = 0x469d5f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477710(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477710); }
 let mut pc: u32 = 0x477710;
 loop { match pc {
 0x4223b0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), cpu.ebp); }
  if cpu.zf { pc = 0x42240b; continue; }
  pc = 0x4223ba; continue;
 }
 0x4223ba => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4223e1; continue; }
  pc = 0x4223c4; continue;
 }
 0x4223c4 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x4223c7; continue;
 }
 0x4223c7 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  cpu.push(0x4223d2); f_00422db0(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0xa8u32); cpu.ebx = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x4223c7; continue; }
  pc = 0x4223e0; continue;
 }
 0x4223e0 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x4223e1; continue;
 }
 0x4223e1 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4791e4u32); cpu.edi = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4223ec); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4791e8u32); cpu.push(0x4223f3); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4223f8); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4791e0u32); cpu.push(0x4223ff); cpu.call(t);
  { let v: u32 = cpu.ebp; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x42240b => {
  { let v: u32 = cpu.ebp; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x477710 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0xcu32); cpu.ecx = v; }
  pc = 0x4223b0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0047771b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x47771b); }
 let mut pc: u32 = 0x47771b;
 loop { match pc {
 0x41f940 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4791e8u32); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4791e4u32); cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x41f977; continue; }
  pc = 0x41f961; continue;
 }
 0x41f961 => {
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x41f964); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.ebp; cpu.push(0x41f967); cpu.call(t);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x41f96d); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4791e0u32); cpu.push(0x41f974); cpu.call(t);
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esi), v); }
  pc = 0x41f977; continue;
 }
 0x41f977 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x41f997; continue; }
  pc = 0x41f983; continue;
 }
 0x41f983 => {
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x41f986); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.ebp; cpu.push(0x41f989); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x41f98e); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4791e0u32); cpu.push(0x41f995); cpu.call(t);
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x41f997; continue;
 }
 0x41f997 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x47771b => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x2838u32); cpu.ecx = v; }
  pc = 0x41f940; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477729(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477729); }
 let mut pc: u32 = 0x477729;
 loop { match pc {
 0x469d5f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469d85); f_0046e13b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x477729 => {
  { let v: u32 = 0x47cd60u32; cpu.eax = v; }
  pc = 0x469d5f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477740(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477740); }
 let mut pc: u32 = 0x477740;
 loop { match pc {
 0x424680 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x4246b8; continue; }
  pc = 0x42468d; continue;
 }
 0x42468d => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4791e4u32); cpu.edi = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x424697); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4791e8u32); cpu.push(0x42469e); cpu.call(t);
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4246a4); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4791e0u32); cpu.push(0x4246ab); cpu.call(t);
  { let v: u32 = cpu.ebx; cpu.w32(0x30u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x38u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x34u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4246b8 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x38u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x34u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x477740 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x38u32); cpu.ecx = v; }
  pc = 0x424680; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0047774b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x47774b); }
 let mut pc: u32 = 0x47774b;
 loop { match pc {
 0x469d5f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469d85); f_0046e13b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x47774b => {
  { let v: u32 = 0x47cd90u32; cpu.eax = v; }
  pc = 0x469d5f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477760(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477760); }
 let mut pc: u32 = 0x477760;
 loop { match pc {
 0x477760 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_004247c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477768(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477768); }
 let mut pc: u32 = 0x477768;
 loop { match pc {
 0x469d5f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469d85); f_0046e13b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x477768 => {
  { let v: u32 = 0x47cdb8u32; cpu.eax = v; }
  pc = 0x469d5f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477780(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477780); }
 let mut pc: u32 = 0x477780;
 loop { match pc {
 0x424680 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x4246b8; continue; }
  pc = 0x42468d; continue;
 }
 0x42468d => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4791e4u32); cpu.edi = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x424697); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4791e8u32); cpu.push(0x42469e); cpu.call(t);
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4246a4); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4791e0u32); cpu.push(0x4246ab); cpu.call(t);
  { let v: u32 = cpu.ebx; cpu.w32(0x30u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x38u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x34u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4246b8 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x38u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x34u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x477780 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x38u32); cpu.ecx = v; }
  pc = 0x424680; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0047778b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x47778b); }
 let mut pc: u32 = 0x47778b;
 loop { match pc {
 0x469d5f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469d85); f_0046e13b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x47778b => {
  { let v: u32 = 0x47cde0u32; cpu.eax = v; }
  pc = 0x469d5f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004777a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4777a0); }
 let mut pc: u32 = 0x4777a0;
 loop { match pc {
 0x4777a0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x4u32); cpu.ecx = v; }
  f_0041f5f0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004777ab(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4777ab); }
 let mut pc: u32 = 0x4777ab;
 loop { match pc {
 0x469d5f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469d85); f_0046e13b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4777ab => {
  { let v: u32 = 0x47ce08u32; cpu.eax = v; }
  pc = 0x469d5f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004777c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4777c0); }
 let mut pc: u32 = 0x4777c0;
 loop { match pc {
 0x4777c0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4777c9); f_0046a161(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004777cb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4777cb); }
 let mut pc: u32 = 0x4777cb;
 loop { match pc {
 0x469d5f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469d85); f_0046e13b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4777cb => {
  { let v: u32 = 0x47ce30u32; cpu.eax = v; }
  pc = 0x469d5f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004777e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4777e0); }
 let mut pc: u32 = 0x4777e0;
 loop { match pc {
 0x4777e0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4777e9); f_0046a161(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004777eb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4777eb); }
 let mut pc: u32 = 0x4777eb;
 loop { match pc {
 0x469d5f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469d85); f_0046e13b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4777eb => {
  { let v: u32 = 0x47ce58u32; cpu.eax = v; }
  pc = 0x469d5f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477800(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477800); }
 let mut pc: u32 = 0x477800;
 loop { match pc {
 0x477800 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x477809); f_0046a161(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0047780b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x47780b); }
 let mut pc: u32 = 0x47780b;
 loop { match pc {
 0x469d5f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469d85); f_0046e13b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x47780b => {
  { let v: u32 = 0x47ce80u32; cpu.eax = v; }
  pc = 0x469d5f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477820(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477820); }
 let mut pc: u32 = 0x477820;
 loop { match pc {
 0x477820 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x477829); f_0046a161(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0047782b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x47782b); }
 let mut pc: u32 = 0x47782b;
 loop { match pc {
 0x469d5f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469d85); f_0046e13b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x47782b => {
  { let v: u32 = 0x47cea8u32; cpu.eax = v; }
  pc = 0x469d5f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477840(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477840); }
 let mut pc: u32 = 0x477840;
 loop { match pc {
 0x477840 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0042ba20(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477848(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477848); }
 let mut pc: u32 = 0x477848;
 loop { match pc {
 0x469d5f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469d85); f_0046e13b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x477848 => {
  { let v: u32 = 0x47ced0u32; cpu.eax = v; }
  pc = 0x469d5f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477860(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477860); }
 let mut pc: u32 = 0x477860;
 loop { match pc {
 0x477860 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x8u32); cpu.ecx = v; }
  f_0041f5f0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0047786b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x47786b); }
 let mut pc: u32 = 0x47786b;
 loop { match pc {
 0x47786b => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x14u32); cpu.ecx = v; }
  f_0041f5f0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477876(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477876); }
 let mut pc: u32 = 0x477876;
 loop { match pc {
 0x477876 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x20u32); cpu.ecx = v; }
  f_0041f5f0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477881(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477881); }
 let mut pc: u32 = 0x477881;
 loop { match pc {
 0x469d5f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469d85); f_0046e13b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x477881 => {
  { let v: u32 = 0x47cef8u32; cpu.eax = v; }
  pc = 0x469d5f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477890(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477890); }
 let mut pc: u32 = 0x477890;
 loop { match pc {
 0x477890 => {
  { let v: u32 = 0xffffff68u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0041f5f0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0047789b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x47789b); }
 let mut pc: u32 = 0x47789b;
 loop { match pc {
 0x47789b => {
  { let v: u32 = 0xffffff44u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0042a9b0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004778a6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4778a6); }
 let mut pc: u32 = 0x4778a6;
 loop { match pc {
 0x469d5f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469d85); f_0046e13b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4778a6 => {
  { let v: u32 = 0x47cf30u32; cpu.eax = v; }
  pc = 0x469d5f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004778b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4778b0); }
 let mut pc: u32 = 0x4778b0;
 loop { match pc {
 0x4778b0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x104u32); cpu.ecx = v; }
  f_0041f5f0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004778be(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4778be); }
 let mut pc: u32 = 0x4778be;
 loop { match pc {
 0x469d5f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469d85); f_0046e13b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4778be => {
  { let v: u32 = 0x47cf60u32; cpu.eax = v; }
  pc = 0x469d5f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004778d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4778d0); }
 let mut pc: u32 = 0x4778d0;
 loop { match pc {
 0x4778d0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4778d9); f_0046a161(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004778db(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4778db); }
 let mut pc: u32 = 0x4778db;
 loop { match pc {
 0x469d5f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469d85); f_0046e13b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4778db => {
  { let v: u32 = 0x47cf88u32; cpu.eax = v; }
  pc = 0x469d5f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004778f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4778f0); }
 let mut pc: u32 = 0x4778f0;
 loop { match pc {
 0x4778f0 => {
  { let v: u32 = cpu.r32(0xffffff88u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x4778fd); f_004042b0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477901(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477901); }
 let mut pc: u32 = 0x477901;
 loop { match pc {
 0x469d5f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469d85); f_0046e13b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x477901 => {
  { let v: u32 = 0x47cfb0u32; cpu.eax = v; }
  pc = 0x469d5f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477910(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477910); }
 let mut pc: u32 = 0x477910;
 loop { match pc {
 0x42d0a0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.ebx)); cpu.esi = (cpu.esi & 0xffff0000) | v as u32; }
  { cpu.and16((cpu.esi as u16), (cpu.esi as u16)); }
  if cpu.zf { pc = 0x42d17c; continue; }
  pc = 0x42d0b0; continue;
 }
 0x42d0b0 => {
  { let v: u32 = cpu.r32(0x487ac0u32); cpu.ecx = v; }
  { let v: u32 = cpu.esi & 0xffffu32; cpu.esi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(2)); cpu.eax = v; }
  { let v: u16 = cpu.dec16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2)))); cpu.w16(0xfffffffeu32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))), 0x0u16); }
  { let v: u32 = 0xfffffffau32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  if !cpu.zf { pc = 0x42d177; continue; }
  pc = 0x42d0d4; continue;
 }
 0x42d0d4 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x42d0e3; continue; }
  pc = 0x42d0da; continue;
 }
 0x42d0da => {
  { let v: u16 = 0x0u16; cpu.w16(0xc8u32.wrapping_add(cpu.ecx), v); }
  pc = 0x42d0e3; continue;
 }
 0x42d0e3 => {
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x487ad0u32); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x487ad4u32), cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x42d15c; continue; }
  pc = 0x42d0f6; continue;
 }
 0x42d0f6 => {
  { let v: u32 = cpu.r32(0x487accu32); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x10u32); cpu.eax = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.eax; cpu.w32(0x487ad0u32, v); }
  if cpu.zf { pc = 0x42d144; continue; }
  pc = 0x42d108; continue;
 }
 0x42d108 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4791e4u32); cpu.edi = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x42d112); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4791e8u32); cpu.push(0x42d119); cpu.call(t);
  { let v: u32 = cpu.r32(0x487ad0u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x487accu32); cpu.ecx = v; }
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.edx.wrapping_mul(1)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x42d12e); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4790f8u32); cpu.push(0x42d135); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4791f0u32); cpu.push(0x42d13c); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x487accu32, v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x42d15c; continue;
 }
 0x42d144 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  let t = cpu.r32(0x4791f4u32); cpu.push(0x42d150); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4791f0u32); cpu.push(0x42d157); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x487accu32, v); }
  pc = 0x42d15c; continue;
 }
 0x42d15c => {
  { let v: u32 = cpu.r32(0x487accu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x487ad4u32); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u16 = (cpu.esi as u16); cpu.w16(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(2)), v); }
  { let v: u32 = cpu.r32(0x487ad4u32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x487ad4u32, v); }
  pc = 0x42d177; continue;
 }
 0x42d177 => {
  { let v: u16 = 0x0u16; cpu.w16(0x0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x42d17c; continue;
 }
 0x42d17c => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x477910 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x10u32); cpu.ecx = v; }
  pc = 0x42d0a0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0047791b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x47791b); }
 let mut pc: u32 = 0x47791b;
 loop { match pc {
 0x47791b => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x12u32); cpu.ecx = v; }
  f_0041f5f0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477926(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477926); }
 let mut pc: u32 = 0x477926;
 loop { match pc {
 0x469d5f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469d85); f_0046e13b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x477926 => {
  { let v: u32 = 0x47cfd8u32; cpu.eax = v; }
  pc = 0x469d5f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477930(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477930); }
 let mut pc: u32 = 0x477930;
 loop { match pc {
 0x430110 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), cpu.ebp); }
  if cpu.zf { pc = 0x430168; continue; }
  pc = 0x43011a; continue;
 }
 0x43011a => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x43013e; continue; }
  pc = 0x430124; continue;
 }
 0x430124 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x430127; continue;
 }
 0x430127 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  cpu.push(0x430132); f_00430210(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x28u32); cpu.ebx = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x430127; continue; }
  pc = 0x43013d; continue;
 }
 0x43013d => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x43013e; continue;
 }
 0x43013e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4791e4u32); cpu.edi = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x430149); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4791e8u32); cpu.push(0x430150); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x430155); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4791e0u32); cpu.push(0x43015c); cpu.call(t);
  { let v: u32 = cpu.ebp; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x430168 => {
  { let v: u32 = cpu.ebp; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x477930 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0xcu32); cpu.ecx = v; }
  pc = 0x430110; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0047793b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x47793b); }
 let mut pc: u32 = 0x47793b;
 loop { match pc {
 0x430180 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), cpu.ebp); }
  if cpu.zf { pc = 0x4301d8; continue; }
  pc = 0x43018a; continue;
 }
 0x43018a => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4301ae; continue; }
  pc = 0x430194; continue;
 }
 0x430194 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x430197; continue;
 }
 0x430197 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  cpu.push(0x4301a2); f_00430280(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x34u32); cpu.ebx = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x430197; continue; }
  pc = 0x4301ad; continue;
 }
 0x4301ad => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x4301ae; continue;
 }
 0x4301ae => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4791e4u32); cpu.edi = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4301b9); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4791e8u32); cpu.push(0x4301c0); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4301c5); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4791e0u32); cpu.push(0x4301cc); cpu.call(t);
  { let v: u32 = cpu.ebp; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4301d8 => {
  { let v: u32 = cpu.ebp; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x47793b => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x18u32); cpu.ecx = v; }
  pc = 0x430180; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477946(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477946); }
 let mut pc: u32 = 0x477946;
 loop { match pc {
 0x477946 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x24u32); cpu.ecx = v; }
  f_0041f5f0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477951(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477951); }
 let mut pc: u32 = 0x477951;
 loop { match pc {
 0x477951 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x1cu32); cpu.ecx = v; }
  f_0041f5f0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0047795c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x47795c); }
 let mut pc: u32 = 0x47795c;
 loop { match pc {
 0x47795c => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x1cu32); cpu.ecx = v; }
  f_0041f5f0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477967(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477967); }
 let mut pc: u32 = 0x477967;
 loop { match pc {
 0x469d5f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469d85); f_0046e13b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x477967 => {
  { let v: u32 = 0x47d008u32; cpu.eax = v; }
  pc = 0x469d5f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477980(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477980); }
 let mut pc: u32 = 0x477980;
 loop { match pc {
 0x477980 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_00430340(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477988(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477988); }
 let mut pc: u32 = 0x477988;
 loop { match pc {
 0x469d5f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469d85); f_0046e13b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x477988 => {
  { let v: u32 = 0x47d050u32; cpu.eax = v; }
  pc = 0x469d5f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004779a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4779a0); }
 let mut pc: u32 = 0x4779a0;
 loop { match pc {
 0x4779a0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x4u32); cpu.ecx = v; }
  f_0041f5f0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004779ab(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4779ab); }
 let mut pc: u32 = 0x4779ab;
 loop { match pc {
 0x4779ab => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x174u32); cpu.ecx = v; }
  f_0041f5f0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004779b9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4779b9); }
 let mut pc: u32 = 0x4779b9;
 loop { match pc {
 0x469d5f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469d85); f_0046e13b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4779b9 => {
  { let v: u32 = 0x47d078u32; cpu.eax = v; }
  pc = 0x469d5f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004779d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4779d0); }
 let mut pc: u32 = 0x4779d0;
 loop { match pc {
 0x4779d0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4779d9); f_0046a161(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004779db(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4779db); }
 let mut pc: u32 = 0x4779db;
 loop { match pc {
 0x469d5f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469d85); f_0046e13b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4779db => {
  { let v: u32 = 0x47d0a8u32; cpu.eax = v; }
  pc = 0x469d5f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004779f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4779f0); }
 let mut pc: u32 = 0x4779f0;
 loop { match pc {
 0x4779f0 => {
  { let v: u32 = 0xffffffd0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0041f5f0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004779f8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4779f8); }
 let mut pc: u32 = 0x4779f8;
 loop { match pc {
 0x469d5f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469d85); f_0046e13b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4779f8 => {
  { let v: u32 = 0x47d0d0u32; cpu.eax = v; }
  pc = 0x469d5f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477a10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477a10); }
 let mut pc: u32 = 0x477a10;
 loop { match pc {
 0x477a10 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x477a19); f_0046a161(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477a1b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477a1b); }
 let mut pc: u32 = 0x477a1b;
 loop { match pc {
 0x469d5f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469d85); f_0046e13b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x477a1b => {
  { let v: u32 = 0x47d0f8u32; cpu.eax = v; }
  pc = 0x469d5f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477a30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477a30); }
 let mut pc: u32 = 0x477a30;
 loop { match pc {
 0x40bc80 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x404u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x40bc9e; continue; }
  pc = 0x40bc8d; continue;
 }
 0x40bc8d => {
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x47905cu32); cpu.push(0x40bc94); cpu.call(t);
  { let v: u32 = 0x0u32; cpu.w32(0x404u32.wrapping_add(cpu.esi), v); }
  pc = 0x40bc9e; continue;
 }
 0x40bc9e => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x477a30 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  pc = 0x40bc80; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477a38(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477a38); }
 let mut pc: u32 = 0x477a38;
 loop { match pc {
 0x469d5f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469d85); f_0046e13b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x477a38 => {
  { let v: u32 = 0x47d120u32; cpu.eax = v; }
  pc = 0x469d5f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477a50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477a50); }
 let mut pc: u32 = 0x477a50;
 loop { match pc {
 0x40bc80 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x404u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x40bc9e; continue; }
  pc = 0x40bc8d; continue;
 }
 0x40bc8d => {
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x47905cu32); cpu.push(0x40bc94); cpu.call(t);
  { let v: u32 = 0x0u32; cpu.w32(0x404u32.wrapping_add(cpu.esi), v); }
  pc = 0x40bc9e; continue;
 }
 0x40bc9e => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x477a50 => {
  { let v: u32 = 0xfffffbecu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x40bc80; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477a5b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477a5b); }
 let mut pc: u32 = 0x477a5b;
 loop { match pc {
 0x469d5f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469d85); f_0046e13b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x477a5b => {
  { let v: u32 = 0x47d148u32; cpu.eax = v; }
  pc = 0x469d5f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477a70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477a70); }
 let mut pc: u32 = 0x477a70;
 loop { match pc {
 0x477a70 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x4u32); cpu.ecx = v; }
  f_0041f5f0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477a7b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477a7b); }
 let mut pc: u32 = 0x477a7b;
 loop { match pc {
 0x477a7b => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x1b0u32); cpu.ecx = v; }
  f_0041f5f0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477a89(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477a89); }
 let mut pc: u32 = 0x477a89;
 loop { match pc {
 0x469d5f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469d85); f_0046e13b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x477a89 => {
  { let v: u32 = 0x47d170u32; cpu.eax = v; }
  pc = 0x469d5f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477aa0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477aa0); }
 let mut pc: u32 = 0x477aa0;
 loop { match pc {
 0x477aa0 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x477aad); f_004042b0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477ab1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477ab1); }
 let mut pc: u32 = 0x477ab1;
 loop { match pc {
 0x469d5f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469d85); f_0046e13b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x477ab1 => {
  { let v: u32 = 0x47d1a0u32; cpu.eax = v; }
  pc = 0x469d5f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477ac0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477ac0); }
 let mut pc: u32 = 0x477ac0;
 loop { match pc {
 0x477ac0 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x477acd); f_004042b0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477ad1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477ad1); }
 let mut pc: u32 = 0x477ad1;
 loop { match pc {
 0x469d5f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469d85); f_0046e13b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x477ad1 => {
  { let v: u32 = 0x47d1c8u32; cpu.eax = v; }
  pc = 0x469d5f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477ae0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477ae0); }
 let mut pc: u32 = 0x477ae0;
 loop { match pc {
 0x477ae0 => {
  { let v: u32 = cpu.r32(0xfffff7e8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x477aec); f_0046a161(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477aee(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477aee); }
 let mut pc: u32 = 0x477aee;
 loop { match pc {
 0x469d5f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469d85); f_0046e13b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x477aee => {
  { let v: u32 = 0x47d1f0u32; cpu.eax = v; }
  pc = 0x469d5f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477b00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477b00); }
 let mut pc: u32 = 0x477b00;
 loop { match pc {
 0x477b00 => {
  { let v: u32 = cpu.r32(0xffffffc0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffb0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x477b0d); f_004042b0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477b11(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477b11); }
 let mut pc: u32 = 0x477b11;
 loop { match pc {
 0x469d5f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469d85); f_0046e13b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x477b11 => {
  { let v: u32 = 0x47d218u32; cpu.eax = v; }
  pc = 0x469d5f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477b20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477b20); }
 let mut pc: u32 = 0x477b20;
 loop { match pc {
 0x477b20 => {
  { let v: u32 = 0xfffffec4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_00461a00(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477b2b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477b2b); }
 let mut pc: u32 = 0x477b2b;
 loop { match pc {
 0x469d5f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469d85); f_0046e13b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x477b2b => {
  { let v: u32 = 0x47d240u32; cpu.eax = v; }
  pc = 0x469d5f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477b40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477b40); }
 let mut pc: u32 = 0x477b40;
 loop { match pc {
 0x477b40 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x477b49); f_0046a161(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477b4b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477b4b); }
 let mut pc: u32 = 0x477b4b;
 loop { match pc {
 0x477b4b => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x477b54); f_0046a161(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477b56(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477b56); }
 let mut pc: u32 = 0x477b56;
 loop { match pc {
 0x469d5f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469d85); f_0046e13b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x477b56 => {
  { let v: u32 = 0x47d268u32; cpu.eax = v; }
  pc = 0x469d5f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477b60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477b60); }
 let mut pc: u32 = 0x477b60;
 loop { match pc {
 0x477b60 => {
  { let v: u32 = cpu.r32(0xffffff84u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x477b69); f_0046a161(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477b6b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477b6b); }
 let mut pc: u32 = 0x477b6b;
 loop { match pc {
 0x469d5f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469d85); f_0046e13b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x477b6b => {
  { let v: u32 = 0x47d298u32; cpu.eax = v; }
  pc = 0x469d5f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477b80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477b80); }
 let mut pc: u32 = 0x477b80;
 loop { match pc {
 0x477b80 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x477b89); f_0046a161(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477b8b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477b8b); }
 let mut pc: u32 = 0x477b8b;
 loop { match pc {
 0x469d5f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x469d85); f_0046e13b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x477b8b => {
  { let v: u32 = 0x47d2c0u32; cpu.eax = v; }
  pc = 0x469d5f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00477ba0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x477ba0); }
 let mut pc: u32 = 0x477ba0;
 loop { match pc {
 0x40bc80 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x404u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x40bc9e; continue; }
  pc = 0x40bc8d; continue;
 }
 0x40bc8d => {
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x47905cu32); cpu.push(0x40bc94); cpu.call(t);
  { let v: u32 = 0x0u32; cpu.w32(0x404u32.wrapping_add(cpu.esi), v); }
  pc = 0x40bc9e; continue;
 }
 0x40bc9e => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x477ba0 => {
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x6c8u32); cpu.ecx = v; }
  pc = 0x40bc80; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
