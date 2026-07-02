//! Runtime game-specific KiriKiri scheme data.

use crate::crypto::bootstrap_key::BootstrapDerivedKeys;
use std::collections::HashMap;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CryptVariant {
    CxEncryption,
    SenrenCxCrypt,
    CabbageCxCrypt,
    NanaCxCrypt,
    RiddleCxCrypt,
    HxCrypt,
    HxCryptLite,
    Unknown,
}

#[derive(Debug, Clone)]
pub struct GameScheme {
    pub title: String,
    pub variant: CryptVariant,
    pub mask: u32,
    pub offset: u32,
    pub prolog_order: [u8; 3],
    pub odd_branch_order: [u8; 6],
    pub even_branch_order: [u8; 8],
    pub control_block: Option<Vec<u32>>,
    pub tpm_file_name: Option<String>,
    pub startup_tjs_not_encrypted: bool,
    pub obfuscated_index: bool,
    pub hash_after_crypt: bool,
    pub nana_random_seed: Option<u32>,
    pub yuz_key: Option<Vec<u32>>,
    pub riddle_key1: Option<u32>,
    pub riddle_key2: Option<u32>,
    pub hx_filter_key: Option<u64>,
    pub hx_random_type: Option<i32>,
    pub hx_names_file: Option<String>,
    pub hx_index_key1: Option<Vec<u8>>,
    pub hx_index_key2: Option<Vec<u8>>,
    pub hx_index_key_dict: HashMap<String, HxIndexKey>,
    pub hx_derived_index_keys: Option<HxDerivedIndexKeys>,
}

#[derive(Debug, Clone)]
pub struct HxIndexKey {
    pub key1: Vec<u8>,
    pub key2: Vec<u8>,
}

#[derive(Debug, Clone)]
pub struct HxDerivedIndexKeys {
    pub default: HxIndexKey,
    pub alternate: HxIndexKey,
}

impl GameScheme {
    // Creates a Magalumina HxCrypt scheme from statically derived bootstrap keys.
    pub fn magalumina_from_bootstrap_keys(keys: &BootstrapDerivedKeys) -> Self {
        Self {
            title: "Magalumina".to_owned(),
            variant: CryptVariant::HxCrypt,
            mask: keys.params.mask,
            offset: keys.params.offset,
            prolog_order: keys.params.prolog_order,
            odd_branch_order: keys.params.odd_branch_order,
            even_branch_order: keys.params.even_branch_order,
            control_block: Some(keys.control_block.clone()),
            tpm_file_name: None,
            startup_tjs_not_encrypted: false,
            obfuscated_index: false,
            hash_after_crypt: false,
            nana_random_seed: None,
            yuz_key: None,
            riddle_key1: None,
            riddle_key2: None,
            hx_filter_key: Some(keys.hx_filter_key),
            hx_random_type: Some(keys.params.hx_random_type),
            hx_names_file: None,
            hx_index_key1: None,
            hx_index_key2: None,
            hx_index_key_dict: HashMap::new(),
            hx_derived_index_keys: Some(HxDerivedIndexKeys {
                default: HxIndexKey {
                    key1: keys.hx_table_keys.default_key1.to_vec(),
                    key2: keys.hx_table_keys.default_key2.to_vec(),
                },
                alternate: HxIndexKey {
                    key1: keys.hx_table_keys.alternate_key1.to_vec(),
                    key2: keys.hx_table_keys.alternate_key2.to_vec(),
                },
            }),
        }
    }

    // Returns whether supported by CX decoder.
    pub fn is_supported_by_cx_decoder(&self) -> bool {
        match self.variant {
            CryptVariant::CxEncryption
            | CryptVariant::SenrenCxCrypt
            | CryptVariant::CabbageCxCrypt
            | CryptVariant::NanaCxCrypt => true,
            CryptVariant::HxCrypt => {
                self.hx_filter_key.is_some()
                    && ((self.hx_index_key1.is_some() && self.hx_index_key2.is_some())
                        || !self.hx_index_key_dict.is_empty()
                        || self.hx_derived_index_keys.is_some())
            }
            _ => false,
        }
    }

    // Converts this value to CX scheme.
    pub fn to_cx_scheme(&self) -> crate::crypto::hxv4_shellcode::CxScheme {
        crate::crypto::hxv4_shellcode::CxScheme {
            mask: self.mask,
            offset: self.offset,
            prolog_order: self.prolog_order,
            odd_branch_order: self.odd_branch_order,
            even_branch_order: self.even_branch_order,
            control_block: self.control_block.clone(),
            tpm_file_name: self.tpm_file_name.clone(),
            nana_random_seed: self.nana_random_seed,
            hx_random_type: self.hx_random_type,
        }
    }

    // Converts this value to XP3 HX options.
    pub fn to_xp3_hx_options(
        &self,
        archive_dir: Option<&Path>,
    ) -> crate::r#struct::xp3::Xp3HxOptions {
        let names_file = self
            .hx_names_file
            .as_deref()
            .map(|name| archive_dir.map_or_else(|| name.into(), |dir| dir.join(name)));
        let index_key_dict = self
            .hx_index_key_dict
            .iter()
            .map(|(name, key)| {
                (
                    name.clone(),
                    crate::r#struct::xp3::Xp3HxIndexKey {
                        key1: key.key1.clone(),
                        key2: key.key2.clone(),
                    },
                )
            })
            .collect();
        crate::r#struct::xp3::Xp3HxOptions {
            index_key1: self.hx_index_key1.clone(),
            index_key2: self.hx_index_key2.clone(),
            index_key_dict,
            derived_index_keys: self.hx_derived_index_keys.as_ref().map(|keys| {
                crate::r#struct::xp3::Xp3HxDerivedIndexKeys {
                    default: crate::r#struct::xp3::Xp3HxIndexKey {
                        key1: keys.default.key1.clone(),
                        key2: keys.default.key2.clone(),
                    },
                    alternate: crate::r#struct::xp3::Xp3HxIndexKey {
                        key1: keys.alternate.key1.clone(),
                        key2: keys.alternate.key2.clone(),
                    },
                }
            }),
            names_file,
        }
    }
}
