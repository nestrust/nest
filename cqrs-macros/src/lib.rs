#![allow(non_snake_case)]

use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::quote;
use syn::parse::{Parse, ParseStream};
use syn::{
    Attribute, ImplItem, ItemImpl, ItemStruct, Result, Token, Type, parse_macro_input,
    punctuated::Punctuated,
};

#[proc_macro_attribute]
pub fn CommandHandler(args: TokenStream, input: TokenStream) -> TokenStream {
    let item = parse_macro_input!(input as ItemStruct);
    let command = parse_macro_input!(args as TypeArg).0;
    let ty = &item.ident;
    quote! {
        #item

        impl #ty {
            pub fn command_handler_metadata() -> ::cqrs::CommandHandlerMetadata {
                ::cqrs::command_handler(::std::any::type_name::<#command>(), ::std::any::type_name::<Self>())
            }
        }
    }
    .into()
}

#[proc_macro_attribute]
pub fn QueryHandler(args: TokenStream, input: TokenStream) -> TokenStream {
    let item = parse_macro_input!(input as ItemStruct);
    let query_ty = parse_macro_input!(args as TypeArg).0;
    let ty = &item.ident;
    quote! {
        #item

        impl #ty {
            pub fn query_handler_metadata() -> ::cqrs::QueryHandlerMetadata {
                ::cqrs::query_handler(::std::any::type_name::<#query_ty>(), ::std::any::type_name::<Self>())
            }
        }
    }
    .into()
}

#[proc_macro_attribute]
pub fn EventsHandler(args: TokenStream, input: TokenStream) -> TokenStream {
    let item = parse_macro_input!(input as ItemStruct);
    let events = parse_macro_input!(args as TypeArray).0;
    let ty = &item.ident;
    let event_names = events
        .iter()
        .map(|event| quote!(::std::any::type_name::<#event>()));
    quote! {
        #item

        impl #ty {
            pub fn events_handler_metadata() -> ::cqrs::EventHandlerMetadata {
                ::cqrs::events_handler([#(#event_names),*], ::std::any::type_name::<Self>())
            }
        }
    }
    .into()
}

#[proc_macro_attribute]
pub fn Sagas(_args: TokenStream, input: TokenStream) -> TokenStream {
    collect_method_decorators(
        input,
        &["Saga"],
        "saga_metadata",
        quote!(::cqrs::SagaMetadata),
    )
}

fn collect_method_decorators(
    input: TokenStream,
    names: &[&str],
    fn_name: &str,
    metadata_ty: TokenStream2,
) -> TokenStream {
    let mut item = parse_macro_input!(input as ItemImpl);
    let owner_ty = match item.self_ty.as_ref() {
        Type::Path(path) => path,
        _ => {
            return syn::Error::new_spanned(&item.self_ty, "decorator can only decorate impl Type")
                .to_compile_error()
                .into();
        }
    };
    let generated_fn = syn::Ident::new(fn_name, proc_macro2::Span::call_site());
    let mut entries = Vec::new();
    for impl_item in item.items.iter_mut() {
        let ImplItem::Fn(method) = impl_item else {
            continue;
        };
        let method_name = method.sig.ident.to_string();
        let mut retained = Vec::new();
        for attr in method.attrs.drain(..) {
            if attr_name(&attr)
                .as_deref()
                .is_some_and(|attr_name| names.iter().any(|name| attr_name == *name))
            {
                entries.push(quote!((#method_name, ::cqrs::saga(#method_name))));
            } else {
                retained.push(attr);
            }
        }
        method.attrs = retained;
    }

    quote! {
        #item

        impl #owner_ty {
            pub fn #generated_fn() -> Vec<(&'static str, #metadata_ty)> {
                vec![#(#entries),*]
            }
        }
    }
    .into()
}

struct TypeArg(Type);

impl Parse for TypeArg {
    fn parse(input: ParseStream<'_>) -> Result<Self> {
        Ok(Self(input.parse()?))
    }
}

struct TypeArray(Vec<Type>);

impl Parse for TypeArray {
    fn parse(input: ParseStream<'_>) -> Result<Self> {
        let values = Punctuated::<Type, Token![,]>::parse_terminated(input)?;
        Ok(Self(values.into_iter().collect()))
    }
}

fn attr_name(attr: &Attribute) -> Option<String> {
    attr.path()
        .segments
        .last()
        .map(|segment| segment.ident.to_string())
}
