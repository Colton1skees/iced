// SPDX-License-Identifier: MIT
// Copyright (C) 2018-present iced project and contributors

use crate::formatter::tests::enums::OptionsProps;
use crate::formatter::tests::opt_value::OptionValue;
use crate::*;
use alloc::string::String;
use alloc::vec::Vec;

pub struct OptionsInstructionInfo {
	pub bitness: u32,
	pub hex_bytes: String,
	pub ip: u64,
	pub decoder_options: u32,
	pub line_number: u32,
	pub code: Code,
	pub vec: Vec<(OptionsProps, OptionValue)>,
}

impl OptionsInstructionInfo {
	#[cfg(any(feature = "gas", feature = "intel", feature = "masm", feature = "nasm"))]
	pub fn initialize_options(&self, options: &mut FormatterOptions) {
		for info in &self.vec {
			info.1.initialize_options(options, info.0);
		}
	}

	#[cfg(feature = "fast_fmt")]
	pub fn initialize_options_fast(&self, options: &mut FastFormatterOptions) {
		for info in &self.vec {
			info.1.initialize_options_fast(options, info.0);
		}
	}

	pub fn initialize_decoder(&self, decoder: &mut Decoder<'_>) {
		for info in &self.vec {
			info.1.initialize_decoder(decoder, info.0);
		}
	}
}
