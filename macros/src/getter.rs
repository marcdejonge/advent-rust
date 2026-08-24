use proc_macro2::TokenStream;
use syn::{spanned::Spanned, *};

pub(crate) fn generate_from(
    GetterConfig { filtered_input, name, ty, variants }: GetterConfig,
) -> Result<TokenStream> {
    let function_name = Ident::new(&format!("get_{}", name), name.span());
    let enum_name = &filtered_input.ident;
    let variants = variants
        .iter()
        .map(|(name, expr)| {
            quote::quote! {
                Self::#name => #expr
            }
        })
        .collect::<Vec<_>>();

    Ok(quote::quote! {
        #filtered_input

        impl #enum_name {
            pub fn #function_name(&self) -> #ty {
                match self {
                    #(#variants),*
                }
            }
        }
    })
}

pub(crate) struct GetterConfig {
    filtered_input: DeriveInput,
    name: Ident,
    ty: Type,
    variants: Vec<(Ident, Expr)>,
}

pub(crate) struct GetterArgs {
    name: Ident,
    ty: Type,
}

impl parse::Parse for GetterArgs {
    fn parse(input: parse::ParseStream<'_>) -> Result<Self> {
        let ident = input.parse::<Ident>()?;
        input.parse::<Token![,]>()?;
        let ty = input.parse::<Type>()?;
        Ok(Self { name: ident, ty })
    }
}

impl GetterArgs {
    pub(crate) fn into_config(self, mut item: DeriveInput) -> Result<GetterConfig> {
        let mut variants = Vec::new();
        if let Data::Enum(DataEnum { variants: enum_variants, .. }) = &mut item.data {
            for variant in enum_variants {
                let variant_attrs: Vec<_> = variant
                    .attrs
                    .extract_if(0..variant.attrs.len(), |attr| {
                        if let Meta::NameValue(MetaNameValue { path, value, .. }) = &attr.meta
                            && path.is_ident(&self.name)
                        {
                            variants.push((variant.ident.clone(), value.clone()));
                            true
                        } else {
                            false
                        }
                    })
                    .collect();

                if variant_attrs.is_empty() {
                    return Err(Error::new(
                        variant.ident.span(),
                        format!(
                            "Missing attribute for {} getter, consider adding #[{} = ..]",
                            self.name, self.name
                        ),
                    ));
                } else if variant_attrs.len() > 1 {
                    return Err(Error::new(
                        variant.ident.span(),
                        format!("Multiple attributes for {} getter", self.name),
                    ));
                }
            }
        } else {
            return Err(Error::new(item.span(), "expected enum"));
        }

        Ok(GetterConfig { filtered_input: item.clone(), name: self.name, ty: self.ty, variants })
    }
}
