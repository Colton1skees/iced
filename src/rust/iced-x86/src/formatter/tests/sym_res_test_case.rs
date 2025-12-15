// SPDX-License-Identifier: MIT
// Copyright (C) 2018-present iced project and contributors

use crate::formatter::tests::enums::OptionsProps;
use crate::formatter::tests::opt_value::OptionValue;
use crate::*;
use alloc::string::String;
use alloc::vec::Vec;

pub struct SymbolResolverTestCase {
	pub bitness: u32,
	pub hex_bytes: String,
	pub ip: u64,
	pub decoder_options: u32,
	pub line_number: u32,
	pub code: Code,
	pub options: Vec<(OptionsProps, OptionValue)>,
	pub symbol_results: Vec<SymbolResultTestCase>,
}

pub struct SymbolResultTestCase {
	pub address: u64,
	pub symbol_address: u64,
	pub address_size: u32,
	pub flags: u32, // SymbolFlags
	pub memory_size: Option<MemorySize>,
	pub symbol_parts: Vec<String>,
}
