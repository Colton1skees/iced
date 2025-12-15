// SPDX-License-Identifier: MIT
// Copyright (C) 2018-present iced project and contributors

use crate::Register;
use alloc::string::String;
use alloc::vec::Vec;

pub struct VARegisterValue {
	pub register: Register,
	pub element_index: usize,
	pub element_size: usize,
	pub value: u64,
}

pub struct VirtualAddressTestCase {
	pub bitness: u32,
	pub hex_bytes: String,
	pub decoder_options: u32,
	pub operand: i32,
	#[allow(dead_code)]
	pub used_mem_index: i32,
	pub element_index: usize,
	pub expected_value: u64,
	pub register_values: Vec<VARegisterValue>,
}
