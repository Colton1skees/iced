// SPDX-License-Identifier: MIT
// Copyright (C) 2018-present iced project and contributors

use crate::iced_constants::IcedConstants;
use crate::*;
use alloc::string::String;

#[cfg(feature = "mvex")]
#[derive(Default)]
pub struct MvexDecoderInfo {
	pub eviction_hint: bool,
	pub reg_mem_conv: MvexRegMemConv,
}

#[derive(Default)]
pub struct DecoderTestCase {
	#[allow(dead_code)]
	pub line_number: u32,
	pub test_options: u32,
	pub decoder_error: DecoderError,
	pub decoder_options: u32,
	pub bitness: u32,
	pub hex_bytes: String,
	pub ip: u64,
	pub encoded_hex_bytes: String,
	pub code: Code,
	pub mnemonic: Mnemonic,
	pub op_count: u32,
	pub zeroing_masking: bool,
	pub suppress_all_exceptions: bool,
	pub is_broadcast: bool,
	pub has_xacquire_prefix: bool,
	pub has_xrelease_prefix: bool,
	pub has_repe_prefix: bool,
	pub has_repne_prefix: bool,
	pub has_lock_prefix: bool,
	pub vsib_bitness: u32,
	pub op_mask: Register,
	pub rounding_control: RoundingControl,
	pub op_kinds: [OpKind; IcedConstants::MAX_OP_COUNT],
	pub segment_prefix: Register,
	pub memory_segment: Register,
	pub memory_base: Register,
	pub memory_index: Register,
	pub memory_displ_size: u32,
	pub memory_size: MemorySize,
	pub memory_index_scale: u32,
	pub memory_displacement: u64,
	pub immediate: u64,
	pub immediate_2nd: u8,
	pub near_branch: u64,
	pub far_branch: u32,
	pub far_branch_selector: u16,
	pub op_registers: [Register; IcedConstants::MAX_OP_COUNT],
	pub constant_offsets: ConstantOffsets,
	#[cfg(feature = "mvex")]
	pub mvex: MvexDecoderInfo,
}
