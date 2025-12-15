// SPDX-License-Identifier: MIT
// Copyright (C) 2018-present iced project and contributors

use crate::*;
use alloc::string::String;

#[allow(dead_code)]
pub struct DecoderMemoryTestCase {
	pub bitness: u32,
	pub hex_bytes: String,
	pub ip: u64,
	pub code: Code,
	pub register: Register,
	pub prefix_segment: Register,
	pub segment: Register,
	pub base_register: Register,
	pub index_register: Register,
	pub scale: u32,
	pub displacement: u64,
	pub displ_size: u32,
	pub constant_offsets: ConstantOffsets,
	pub encoded_hex_bytes: String,
	pub decoder_options: u32,
	pub line_number: u32,
	pub test_options: u32,
}
