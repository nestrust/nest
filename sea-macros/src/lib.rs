#![allow(non_snake_case)]

use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::{format_ident, quote};
use syn::parse::{Parse, ParseStream, Parser};
use syn::{
    Attribute, Expr, ExprLit, Field, Fields, Ident, ItemStruct, Lit, Result, Token, Type,
    parse_macro_input, parse_quote, punctuated::Punctuated,
};

#[proc_macro_attribute]
pub fn Entity(args: TokenStream, input: TokenStream) -> TokenStream {
    expand_entity(args, input)
}

#[proc_macro_attribute]
pub fn entity(args: TokenStream, input: TokenStream) -> TokenStream {
    expand_entity(args, input)
}

fn expand_entity(args: TokenStream, input: TokenStream) -> TokenStream {
    let options = parse_macro_input!(args as EntityArgs);
    let mut item = parse_macro_input!(input as ItemStruct);
    let mut relations = Vec::new();

    ensure_derive(&mut item, "Clone");
    ensure_derive(&mut item, "Debug");
    ensure_derive(&mut item, "PartialEq");
    ensure_derive(&mut item, "sea_orm::DeriveEntityModel");
    let table_name = &options.table_name;
    item.attrs
        .push(parse_quote!(#[sea_orm(table_name = #table_name)]));

    if let Fields::Named(fields) = &mut item.fields {
        let mut kept_fields = Punctuated::new();
        if options.base_entity {
            kept_fields.push(parse_quote!(
                #[sea_orm(primary_key, auto_increment = false)]
                pub id: sea_orm::prelude::Uuid
            ));
            kept_fields.push(parse_quote!(pub created_at: sea_orm::prelude::DateTimeWithTimeZone));
            kept_fields.push(parse_quote!(pub updated_at: sea_orm::prelude::DateTimeWithTimeZone));
            kept_fields
                .push(parse_quote!(pub deleted_at: Option<sea_orm::prelude::DateTimeWithTimeZone>));
            kept_fields.push(parse_quote!(pub created_by: Option<sea_orm::prelude::Uuid>));
            kept_fields.push(parse_quote!(pub updated_by: Option<sea_orm::prelude::Uuid>));
            kept_fields.push(parse_quote!(pub deleted_by: Option<sea_orm::prelude::Uuid>));
            kept_fields.push(parse_quote!(pub performed_by: Option<sea_orm::prelude::Uuid>));
        }

        for mut field in std::mem::take(&mut fields.named) {
            if let Some(relation) = take_relation(&mut field) {
                relations.push(relation);
                continue;
            }
            normalize_column_attrs(&mut field);
            kept_fields.push(field);
        }
        fields.named = kept_fields;
    }

    let relation_enum = relation_enum_tokens(&relations);
    let related_impls = relations.iter().map(related_impl_tokens);

    quote! {
        #item

        #relation_enum

        impl sea_orm::ActiveModelBehavior for ActiveModel {}

        #(#related_impls)*
    }
    .into()
}

#[derive(Default)]
struct EntityArgs {
    table_name: String,
    base_entity: bool,
}

impl Parse for EntityArgs {
    fn parse(input: ParseStream<'_>) -> Result<Self> {
        let mut options = Self::default();
        if input.peek(Lit) {
            options.table_name = parse_string(input)?;
            eat_comma(input)?;
        }
        while !input.is_empty() {
            let ident: Ident = input.parse()?;
            if input.peek(Token![=]) {
                input.parse::<Token![=]>()?;
                match ident.to_string().as_str() {
                    "name" | "table_name" => options.table_name = parse_string(input)?,
                    "base_entity" | "base" => options.base_entity = parse_bool(input)?,
                    other => {
                        return Err(syn::Error::new_spanned(
                            ident,
                            format!("unsupported Entity option `{other}`"),
                        ));
                    }
                }
            } else if matches!(ident.to_string().as_str(), "base_entity" | "base") {
                options.base_entity = true;
            } else {
                return Err(syn::Error::new_spanned(ident, "unsupported Entity option"));
            }
            eat_comma(input)?;
        }
        if options.table_name.is_empty() {
            return Err(input.error("Entity requires a table name"));
        }
        Ok(options)
    }
}

#[derive(Clone)]
struct RelationAttr {
    variant: Ident,
    target: Type,
    target_path: String,
    from_column: Option<String>,
    to_column: Option<String>,
    kind: RelationKind,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum RelationKind {
    HasOne,
    HasMany,
    BelongsTo,
}

fn take_relation(field: &mut Field) -> Option<RelationAttr> {
    let mut relation = None;
    let mut retained = Vec::new();
    for attr in std::mem::take(&mut field.attrs) {
        if let Some(found) = parse_relation_attr(&attr, field.ident.as_ref()) {
            relation = Some(found);
        } else {
            retained.push(attr);
        }
    }
    field.attrs = retained;
    relation
}

fn parse_relation_attr(attr: &Attribute, fallback: Option<&Ident>) -> Option<RelationAttr> {
    let kind = match attr.path().segments.last()?.ident.to_string().as_str() {
        "OneToMany" | "one_to_many" => RelationKind::HasMany,
        "OneToOne" | "one_to_one" => RelationKind::HasOne,
        "ManyToOne" | "many_to_one" => RelationKind::BelongsTo,
        _ => return None,
    };
    let args = attr
        .parse_args::<RelationArgs>()
        .ok()
        .or_else(|| parse_relation_args_from_tokens(attr))?;
    Some(RelationAttr {
        variant: args
            .variant
            .or_else(|| fallback.cloned())
            .map(pascal_ident)?,
        target: args.target?,
        target_path: args.target_path?,
        from_column: args.from_column,
        to_column: args.to_column,
        kind,
    })
}

fn parse_relation_args_from_tokens(attr: &Attribute) -> Option<RelationArgs> {
    let list = attr.meta.require_list().ok()?;
    let values = quoted_strings(&list.tokens.to_string());
    let target_path = values.first()?.clone();
    let target = syn::parse_str(&target_path).ok()?;
    let variant = values.get(1).map(|value| format_ident!("{}", value));
    Some(RelationArgs {
        target: Some(target),
        target_path: Some(target_path),
        variant,
        from_column: None,
        to_column: None,
    })
}

fn quoted_strings(input: &str) -> Vec<String> {
    let mut values = Vec::new();
    let mut chars = input.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch != '"' {
            continue;
        }
        let mut value = String::new();
        let mut escaped = false;
        for ch in chars.by_ref() {
            if escaped {
                value.push(ch);
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                break;
            } else {
                value.push(ch);
            }
        }
        values.push(value);
    }
    values
}

#[derive(Default)]
struct RelationArgs {
    target: Option<Type>,
    target_path: Option<String>,
    variant: Option<Ident>,
    from_column: Option<String>,
    to_column: Option<String>,
}

impl Parse for RelationArgs {
    fn parse(input: ParseStream<'_>) -> Result<Self> {
        let mut args = Self::default();
        if input.peek(Lit) {
            match input.parse::<Lit>()? {
                Lit::Str(value) => {
                    args.target_path = Some(value.value());
                    args.target = Some(value.parse()?);
                }
                lit => return Err(syn::Error::new_spanned(lit, "expected string literal")),
            }
            eat_comma(input)?;
            if input.peek(Lit) {
                match input.parse::<Lit>()? {
                    Lit::Str(value) => args.variant = Some(format_ident!("{}", value.value())),
                    lit => return Err(syn::Error::new_spanned(lit, "expected string literal")),
                }
                eat_comma(input)?;
            }
        }
        while !input.is_empty() {
            let ident: Ident = input.parse()?;
            input.parse::<Token![=]>()?;
            match ident.to_string().as_str() {
                "target" | "entity" => match input.parse::<Lit>()? {
                    Lit::Str(value) => {
                        args.target_path = Some(value.value());
                        args.target = Some(value.parse()?);
                    }
                    lit => return Err(syn::Error::new_spanned(lit, "expected string literal")),
                },
                "relation" | "name" => match input.parse::<Lit>()? {
                    Lit::Str(value) => args.variant = Some(format_ident!("{}", value.value())),
                    lit => return Err(syn::Error::new_spanned(lit, "expected string literal")),
                },
                "from" => match input.parse::<Lit>()? {
                    Lit::Str(value) => args.from_column = Some(value.value()),
                    lit => return Err(syn::Error::new_spanned(lit, "expected string literal")),
                },
                "to" => match input.parse::<Lit>()? {
                    Lit::Str(value) => args.to_column = Some(value.value()),
                    lit => return Err(syn::Error::new_spanned(lit, "expected string literal")),
                },
                other => {
                    return Err(syn::Error::new_spanned(
                        ident,
                        format!("unsupported relation option `{other}`"),
                    ));
                }
            }
            eat_comma(input)?;
        }
        Ok(args)
    }
}

fn normalize_column_attrs(field: &mut Field) {
    let mut retained = Vec::new();
    for attr in std::mem::take(&mut field.attrs) {
        if attr.path().is_ident("Column") || attr.path().is_ident("column") {
            if let Some(column_attr) = sea_column_attr(&attr) {
                retained.push(column_attr);
            }
        } else if attr.path().is_ident("PrimaryGeneratedColumn")
            || attr.path().is_ident("primary_generated_column")
        {
            retained.push(parse_quote!(#[sea_orm(primary_key, auto_increment = false)]));
        } else {
            retained.push(attr);
        }
    }
    field.attrs = retained;
}

fn sea_column_attr(attr: &Attribute) -> Option<Attribute> {
    let list = attr.meta.require_list().ok()?;
    if list.tokens.is_empty() {
        return None;
    }
    let pairs = Punctuated::<Expr, Token![,]>::parse_terminated
        .parse2(list.tokens.clone())
        .ok()?;
    let mut column_name = None;
    for expr in pairs {
        let Expr::Assign(assign) = expr else {
            continue;
        };
        let Expr::Path(path) = assign.left.as_ref() else {
            continue;
        };
        if path.path.segments.last()?.ident == "name"
            && let Expr::Lit(ExprLit {
                lit: Lit::Str(value),
                ..
            }) = assign.right.as_ref()
        {
            column_name = Some(value.value());
        }
    }
    column_name.map(|name| parse_quote!(#[sea_orm(column_name = #name)]))
}

fn relation_enum_tokens(relations: &[RelationAttr]) -> TokenStream2 {
    let variants = relations.iter().map(|relation| {
        let variant = &relation.variant;
        let target = &relation.target_path;
        match relation.kind {
            RelationKind::HasMany => quote!(#[sea_orm(has_many = #target)] #variant,),
            RelationKind::HasOne => quote!(#[sea_orm(has_one = #target)] #variant,),
            RelationKind::BelongsTo => {
                let from = relation
                    .from_column
                    .clone()
                    .unwrap_or_else(|| format!("Column::{}Id", relation.variant));
                let to = relation
                    .to_column
                    .clone()
                    .unwrap_or_else(|| relation.target_path.replace("::Entity", "::Column::Id"));
                quote!(#[sea_orm(belongs_to = #target, from = #from, to = #to)] #variant,)
            }
        }
    });
    quote! {
        #[derive(Copy, Clone, Debug, sea_orm::EnumIter, sea_orm::DeriveRelation)]
        pub enum Relation {
            #(#variants)*
        }
    }
}

fn related_impl_tokens(relation: &RelationAttr) -> TokenStream2 {
    let target = &relation.target;
    let variant = &relation.variant;
    quote! {
        impl sea_orm::Related<#target> for Entity {
            fn to() -> sea_orm::RelationDef {
                sea_orm::RelationTrait::def(&Relation::#variant)
            }
        }
    }
}

fn ensure_derive(item: &mut ItemStruct, derive: &str) {
    let has_derive = item.attrs.iter().any(|attr| {
        if !attr.path().is_ident("derive") {
            return false;
        }
        let Ok(list) = attr.meta.require_list() else {
            return false;
        };
        Punctuated::<syn::Path, Token![,]>::parse_terminated
            .parse2(list.tokens.clone())
            .is_ok_and(|paths| paths.iter().any(|path| path_string(path) == derive))
    });
    if !has_derive {
        let path: syn::Path = syn::parse_str(derive).expect("valid derive path");
        item.attrs.push(parse_quote!(#[derive(#path)]));
    }
}

fn path_string(path: &syn::Path) -> String {
    path.segments
        .iter()
        .map(|segment| segment.ident.to_string())
        .collect::<Vec<_>>()
        .join("::")
}

fn pascal_ident(ident: Ident) -> Ident {
    let value = ident.to_string();
    let mut output = String::new();
    let mut uppercase = true;
    for ch in value.chars() {
        if ch == '_' || ch == '-' {
            uppercase = true;
            continue;
        }
        if uppercase {
            output.extend(ch.to_uppercase());
            uppercase = false;
        } else {
            output.push(ch);
        }
    }
    format_ident!("{}", output)
}

fn parse_string(input: ParseStream<'_>) -> Result<String> {
    match input.parse::<Lit>()? {
        Lit::Str(value) => Ok(value.value()),
        lit => Err(syn::Error::new_spanned(lit, "expected string literal")),
    }
}

fn parse_bool(input: ParseStream<'_>) -> Result<bool> {
    match input.parse::<Lit>()? {
        Lit::Bool(value) => Ok(value.value),
        lit => Err(syn::Error::new_spanned(lit, "expected boolean literal")),
    }
}

fn eat_comma(input: ParseStream<'_>) -> Result<()> {
    if input.peek(Token![,]) {
        input.parse::<Token![,]>()?;
    }
    Ok(())
}
