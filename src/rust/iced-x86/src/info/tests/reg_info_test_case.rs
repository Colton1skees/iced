// SPDX-License-Identifier: MIT
// Copyright (C) 2018-present iced project and contributors

use crate::*;

#[derive(Default)]
pub struct RegisterInfoTestCase {
	#[allow(dead_code)]
	pub line_number: u32,
	pub register: Register,
	pub number: usize,
	pub base: Register,
	pub full_register: Register,
	pub full_register32: Register,
	pub size: usize,
	pub flags: u32, // RegisterFlags
}
