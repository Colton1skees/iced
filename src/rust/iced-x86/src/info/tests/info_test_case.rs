// SPDX-License-Identifier: MIT
// Copyright (C) 2018-present iced project and contributors

use crate::*;
use alloc::string::String;
use alloc::vec::Vec;

#[derive(Default)]
pub struct InstrInfoTestCase {
	#[allow(dead_code)]
	pub line_number: u32,
	pub bitness: u32,
	pub hex_bytes: String,
	pub ip: u64,
	pub code: Code,
	pub decoder_options: u32,
	pub encoding: EncodingKind,
	pub cpuid_features: Vec<CpuidFeature>,
	pub rflags_read: u32,
	pub rflags_undefined: u32,
	pub rflags_written: u32,
	pub rflags_cleared: u32,
	pub rflags_set: u32,
	pub stack_pointer_increment: i32,
	pub is_privileged: bool,
	pub is_stack_instruction: bool,
	pub is_save_restore_instruction: bool,
	pub is_special: bool,
	pub used_registers: Vec<UsedRegister>,
	pub used_memory: Vec<UsedMemory>,
	pub flow_control: FlowControl,
	pub op0_access: OpAccess,
	pub op1_access: OpAccess,
	pub op2_access: OpAccess,
	pub op3_access: OpAccess,
	pub op4_access: OpAccess,
	pub fpu_top_increment: i32,
	pub fpu_conditional_top: bool,
	pub fpu_writes_top: bool,
}
