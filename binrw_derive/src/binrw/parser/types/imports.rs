use crate::{
    binrw::parser::{attrs, TrySet},
    meta_types::{Enclosure, IdentPatType, IdentTypeMaybeDefault, KeywordToken},
};
use syn::{Ident, Type};

#[derive(Debug, Clone, Default)]
pub(crate) enum Imports {
    #[default]
    None,
    Raw(Ident, Box<Type>),
    List(Vec<Ident>, Vec<Type>),
    Named(Vec<IdentTypeMaybeDefault>),
    // WithContext(Vec<IdentTypeMaybeDefault>),
    // WithContext {
    //     explicit: Vec<IdentTypeMaybeDefault>,
    //     inherited: Vec<Ident>, // Just names (Idents), since types are in the Context
    // },
}

fn imports_from_attr(
    list: Enclosure<IdentPatType, IdentTypeMaybeDefault>, 
    // is_context: bool // Added flag
) -> Imports {
    match list {
        Enclosure::Paren { fields, .. } => {
            if fields.is_empty() {
                Imports::None
            } else {
                let (idents, tys) = fields
                    .into_iter()
                    .map(|field| (field.ident, field.ty))
                    .unzip();
                Imports::List(idents, tys)
            }
        }
        Enclosure::Brace { fields, .. } => {
            if fields.is_empty() {
                Imports::None
            } else {
                let fields_vec = fields.into_iter().collect();
                // if is_context {
                //     Imports::WithContext(fields_vec)
                // } else {
                    Imports::Named(fields_vec)
                // }
            }
        }
    }
}

impl From<attrs::Import> for Imports {
    fn from(value: attrs::Import) -> Self {
        imports_from_attr(value.list)
    }
}

// NEW: Conversion for the context-aware attribute
// impl From<attrs::ImportWithContext> for Imports {
//     fn from(value: attrs::ImportWithContext) -> Self {
//         imports_from_attr(value.list) // IS context
//     }
// }

impl From<attrs::ImportRaw> for Imports {
    fn from(value: attrs::ImportRaw) -> Self {
        Imports::Raw(value.value.ident, value.value.ty.into())
    }
}

impl<T: Into<Imports> + KeywordToken> TrySet<Imports> for T {
    fn try_set(self, to: &mut Imports) -> syn::Result<()> {
        if matches!(*to, Imports::None) {
            *to = self.into();
            Ok(())
        } else {
            Err(syn::Error::new(
                self.keyword_span(),
                "conflicting import keyword",
            ))
        }
    }
}
