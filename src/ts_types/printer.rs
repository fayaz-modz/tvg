use super::types::Type;

pub fn print_type(ty: &Type) -> String {
    match ty {
        Type::Any => "any".to_string(),
        Type::Unknown => "unknown".to_string(),
        Type::Never => "never".to_string(),
        Type::Void => "void".to_string(),
        Type::Undefined => "undefined".to_string(),
        Type::Null => "null".to_string(),
        Type::String => "string".to_string(),
        Type::Number => "number".to_string(),
        Type::Boolean => "boolean".to_string(),
        Type::Symbol => "symbol".to_string(),
        Type::BigInt => "bigint".to_string(),

        Type::StringLiteral(s) => format!("\"{}\"", s.replace('"', "\\\"")),
        Type::NumberLiteral(n) => format!("{}", n),
        Type::BooleanLiteral(b) => format!("{}", b),
        Type::BigIntLiteral(s) => format!("{}n", s),

        Type::Array(element) => format!("{}[]", print_type(element)),

        Type::Tuple(elements) => {
            let elems: Vec<String> = elements.iter().map(print_type).collect();
            format!("[{}]", elems.join(", "))
        }

        Type::Object(obj) => {
            if obj.properties.is_empty()
                && obj.index_signatures.is_empty()
                && obj.call_signatures.is_empty()
            {
                return "{}".to_string();
            }
            let mut parts = Vec::new();
            for (name, prop) in &obj.properties {
                let readonly = if prop.readonly { "readonly " } else { "" };
                let optional = if prop.optional { "?" } else { "" };
                parts.push(format!(
                    "{}{}{}: {}",
                    readonly,
                    name,
                    optional,
                    print_type(&prop.ty)
                ));
            }
            for sig in &obj.index_signatures {
                let readonly = if sig.readonly { "readonly " } else { "" };
                parts.push(format!(
                    "{}[key: {}]: {}",
                    readonly,
                    print_type(&sig.key_type),
                    print_type(&sig.value_type)
                ));
            }
            format!("{{ {} }}", parts.join("; "))
        }

        Type::Function(func) => {
            let type_params = if func.type_parameters.is_empty() {
                String::new()
            } else {
                let params: Vec<String> = func
                    .type_parameters
                    .iter()
                    .map(|p| {
                        let constraint = p
                            .constraint
                            .as_ref()
                            .map(|c| format!(" extends {}", print_type(c)))
                            .unwrap_or_default();
                        format!("{}{}", p.name, constraint)
                    })
                    .collect();
                format!("<{}>", params.join(", "))
            };
            let params: Vec<String> = func
                .parameters
                .iter()
                .map(|p| {
                    let rest = if p.rest { "..." } else { "" };
                    let optional = if p.optional { "?" } else { "" };
                    format!("{}{}{}: {}", rest, p.name, optional, print_type(&p.ty))
                })
                .collect();
            format!(
                "{}({}) => {}",
                type_params,
                params.join(", "),
                print_type(&func.return_type)
            )
        }

        Type::Union(members) => {
            let parts: Vec<String> = members.iter().map(print_type).collect();
            parts.join(" | ")
        }

        Type::Intersection(members) => {
            let parts: Vec<String> = members.iter().map(print_type).collect();
            parts.join(" & ")
        }

        Type::TypeParameter(param) => {
            let constraint = param
                .constraint
                .as_ref()
                .map(|c| format!(" extends {}", print_type(c)))
                .unwrap_or_default();
            format!("{}{}", param.name, constraint)
        }

        Type::Conditional(cond) => {
            format!(
                "{} extends {} ? {} : {}",
                print_type(&cond.check_type),
                print_type(&cond.extends_type),
                print_type(&cond.true_type),
                print_type(&cond.false_type)
            )
        }

        Type::Mapped(mapped) => {
            let readonly = match mapped.readonly_modifier {
                Some(true) => "+readonly ",
                Some(false) => "-readonly ",
                None => "",
            };
            let optional = match mapped.optional_modifier {
                Some(true) => "+?",
                Some(false) => "-?",
                None => "",
            };
            format!(
                "{{ {}[{} in {}]{}: {} }}",
                readonly,
                mapped.type_parameter,
                print_type(&mapped.constraint),
                optional,
                print_type(&mapped.template_type)
            )
        }

        Type::Index(ty) => format!("keyof {}", print_type(ty)),

        Type::IndexedAccess(access) => {
            format!(
                "{}[{}]",
                print_type(&access.object_type),
                print_type(&access.index_type)
            )
        }

        Type::Reference(ref_type) => {
            if ref_type.type_arguments.is_empty() {
                ref_type.name.clone()
            } else {
                let args: Vec<String> = ref_type.type_arguments.iter().map(print_type).collect();
                format!("{}<{}>", ref_type.name, args.join(", "))
            }
        }

        Type::This => "this".to_string(),
    }
}
