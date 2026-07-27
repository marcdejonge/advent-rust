use proc_macro2::TokenStream;
use quote::ToTokens;
use syn::spanned::Spanned;
use syn::*;

pub struct DayTestArgs {
    day: LitInt,
    name: Option<Ident>,
    results: Vec<syn::Expr>,
}

impl syn::parse::Parse for DayTestArgs {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        let day = input.parse::<LitInt>()?;
        let name = match input.parse::<syn::Token![,]>() {
            Ok(_) => Some(input.parse()?),
            Err(_) => None,
        };
        input.parse::<syn::Token![=>]>()?;
        let mut results = vec![];

        loop {
            results.push(input.parse()?);
            if input.is_empty() {
                break;
            } else {
                input.parse::<syn::Token![,]>()?;
            }
        }

        Ok(Self { day, name, results })
    }
}

pub fn generate_from(args: DayTestArgs) -> Result<TokenStream> {
    let DayTestArgs { day, name, results } = args;

    let result_checks = results.into_iter().enumerate().map(|(ix, result)| {
        let function_name = Ident::new(&format!("part{}", ix + 1), result.span());
        let call_name = Ident::new(&format!("calculate_part{}", ix + 1), result.span());
        let expected_string = LitStr::new(
            &format!(
                "Expected output of {}, but was {{:?}}",
                result.to_token_stream()
            ),
            result.span(),
        );

        quote! {
            #[test]
            fn #function_name() {
                let parsed: crate::ParsedInput = advent_lib::parsing::handle_parser_error(INPUT);
                let result = crate::#call_name(&parsed);
                assert_eq!(result, #result, #expected_string, result);
            }
        }
    }).collect::<TokenStream>();

    let (mod_name, file_name) = if let Some(name) = name {
        (
            Ident::new(&format!("test_{}", name), name.span()),
            format!("../../input/day{}_{}.txt", day, name),
        )
    } else {
        (
            Ident::new("test_full", day.span()),
            format!("../../input/day{}.txt", day),
        )
    };

    Ok(quote! {
        #[cfg(test)]
        mod #mod_name {
            const INPUT: &[u8] = include_bytes!(#file_name);

            #result_checks
        }
    })
}
