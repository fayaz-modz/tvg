use std::collections::HashMap;

use super::types::{Type, TypeId};

pub struct TypeChecker {
    types: HashMap<TypeId, Type>,
    next_id: u32,
    builtin_types: BuiltinTypes,
}

struct BuiltinTypes {
    any: TypeId,
    unknown: TypeId,
    never: TypeId,
    void: TypeId,
    undefined: TypeId,
    null: TypeId,
    string: TypeId,
    number: TypeId,
    boolean: TypeId,
    symbol: TypeId,
    bigint: TypeId,
    object: TypeId,
}

impl TypeChecker {
    pub fn new() -> Self {
        let mut checker = Self {
            types: HashMap::new(),
            next_id: 0,
            builtin_types: BuiltinTypes {
                any: TypeId::new(0),
                unknown: TypeId::new(1),
                never: TypeId::new(2),
                void: TypeId::new(3),
                undefined: TypeId::new(4),
                null: TypeId::new(5),
                string: TypeId::new(6),
                number: TypeId::new(7),
                boolean: TypeId::new(8),
                symbol: TypeId::new(9),
                bigint: TypeId::new(10),
                object: TypeId::new(11),
            },
        };
        checker.register_builtin_types();
        checker
    }

    fn register_builtin_types(&mut self) {
        self.types.insert(self.builtin_types.any, Type::Any);
        self.types.insert(self.builtin_types.unknown, Type::Unknown);
        self.types.insert(self.builtin_types.never, Type::Never);
        self.types.insert(self.builtin_types.void, Type::Void);
        self.types.insert(self.builtin_types.undefined, Type::Undefined);
        self.types.insert(self.builtin_types.null, Type::Null);
        self.types.insert(self.builtin_types.string, Type::String);
        self.types.insert(self.builtin_types.number, Type::Number);
        self.types.insert(self.builtin_types.boolean, Type::Boolean);
        self.types.insert(self.builtin_types.symbol, Type::Symbol);
        self.types.insert(self.builtin_types.bigint, Type::BigInt);
        self.types.insert(self.builtin_types.object, Type::Object(Default::default()));
    }

    pub fn any_type(&self) -> TypeId { self.builtin_types.any }
    pub fn unknown_type(&self) -> TypeId { self.builtin_types.unknown }
    pub fn never_type(&self) -> TypeId { self.builtin_types.never }
    pub fn void_type(&self) -> TypeId { self.builtin_types.void }
    pub fn undefined_type(&self) -> TypeId { self.builtin_types.undefined }
    pub fn null_type(&self) -> TypeId { self.builtin_types.null }
    pub fn string_type(&self) -> TypeId { self.builtin_types.string }
    pub fn number_type(&self) -> TypeId { self.builtin_types.number }
    pub fn boolean_type(&self) -> TypeId { self.builtin_types.boolean }
    pub fn symbol_type(&self) -> TypeId { self.builtin_types.symbol }
    pub fn bigint_type(&self) -> TypeId { self.builtin_types.bigint }

    pub fn get_type(&self, id: TypeId) -> Option<&Type> {
        self.types.get(&id)
    }

    pub fn create_type(&mut self, ty: Type) -> TypeId {
        let id = TypeId::new(self.next_id);
        self.next_id += 1;
        self.types.insert(id, ty);
        id
    }

    pub fn string_literal_type(&mut self, value: String) -> TypeId {
        self.create_type(Type::StringLiteral(value))
    }

    pub fn number_literal_type(&mut self, value: f64) -> TypeId {
        self.create_type(Type::NumberLiteral(value))
    }

    pub fn boolean_literal_type(&mut self, value: bool) -> TypeId {
        self.create_type(Type::BooleanLiteral(value))
    }

    pub fn array_type(&mut self, element_type: TypeId) -> TypeId {
        let element = self.get_type(element_type).cloned().unwrap_or(Type::Any);
        self.create_type(Type::Array(Box::new(element)))
    }

    pub fn union_type(&mut self, types: Vec<TypeId>) -> TypeId {
        let members: Vec<Type> = types.iter()
            .filter_map(|id| self.get_type(*id).cloned())
            .collect();
        if members.len() == 1 { return types[0]; }
        self.create_type(Type::Union(members))
    }

    pub fn intersection_type(&mut self, types: Vec<TypeId>) -> TypeId {
        let members: Vec<Type> = types.iter()
            .filter_map(|id| self.get_type(*id).cloned())
            .collect();
        if members.len() == 1 { return types[0]; }
        self.create_type(Type::Intersection(members))
    }

    pub fn is_assignable_to(&self, source: TypeId, target: TypeId) -> bool {
        if source == target { return true; }
        let source_type = match self.get_type(source) { Some(t) => t, None => return false };
        let target_type = match self.get_type(target) { Some(t) => t, None => return false };
        source_type.is_assignable_to(target_type)
    }

    /// Infer the type of a literal value using tree-sitter node kind.
    /// `kind` is the tree-sitter node type (e.g. "number", "string", "true").
    /// `text` is the full source text of the node.
    pub fn type_of_literal(&mut self, kind: &str, text: &str) -> TypeId {
        match kind {
            "string" | "template_string" => {
                let value = text
                    .trim_start_matches(['"', '\'', '`'])
                    .trim_end_matches(['"', '\'', '`']);
                self.string_literal_type(value.to_string())
            }
            "number" => {
                if let Ok(n) = text.parse::<f64>() {
                    self.number_literal_type(n)
                } else {
                    self.number_type()
                }
            }
            "true" => self.boolean_literal_type(true),
            "false" => self.boolean_literal_type(false),
            "null" => self.null_type(),
            "undefined" => self.undefined_type(),
            _ => self.any_type(),
        }
    }
}

impl Default for TypeChecker {
    fn default() -> Self {
        Self::new()
    }
}
