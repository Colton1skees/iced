// SPDX-License-Identifier: MIT
// Copyright (C) 2018-present iced project and contributors

use crate::*;

#[derive(Default)]
pub struct MemorySizeInfoTestCase {
	#[allow(dead_code)]
	pub line_number: u32,
	pub memory_size: MemorySize,
	pub size: usize,
	pub element_size: usize,
	pub element_type: MemorySize,
	pub element_count: usize,
	pub flags: u32, // MemorySizeFlags
}
