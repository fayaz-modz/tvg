use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TypeId(pub u32);

impl TypeId {
    pub fn new(id: u32) -> Self {
        Self(id)
    }
}

bitflags::bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct TypeFlags: u32 {
        const NONE = 0;
        const ANY = 1 << 0;
        const UNKNOWN = 1 << 1;
        const STRING = 1 << 2;
        const NUMBER = 1 << 3;
        const BOOLEAN = 1 << 4;
        const VOID = 1 << 5;
        const UNDEFINED = 1 << 6;
        const NULL = 1 << 7;
        const NEVER = 1 << 8;
        const SYMBOL = 1 << 9;
        const BIGINT = 1 << 10;
        const STRING_LITERAL = 1 << 11;
        const NUMBER_LITERAL = 1 << 12;
        const BOOLEAN_LITERAL = 1 << 13;
        const BIGINT_LITERAL = 1 << 14;
        const ENUM_LITERAL = 1 << 15;
        const OBJECT = 1 << 16;
        const UNION = 1 << 17;
        const INTERSECTION = 1 << 18;
        const FUNCTION = 1 << 19;
        const TUPLE = 1 << 20;
        const ARRAY = 1 << 21;
        const TYPE_PARAMETER = 1 << 22;
        const CONDITIONAL = 1 << 23;
        const MAPPED = 1 << 24;
        const INDEX = 1 << 25;
        const INDEXED_ACCESS = 1 << 26;
        const LITERAL = Self::STRING_LITERAL.bits() | Self::NUMBER_LITERAL.bits()
            | Self::BOOLEAN_LITERAL.bits() | Self::BIGINT_LITERAL.bits()
            | Self::ENUM_LITERAL.bits();
        const PRIMITIVE = Self::STRING.bits() | Self::NUMBER.bits() | Self::BOOLEAN.bits()
            | Self::VOID.bits() | Self::UNDEFINED.bits() | Self::NULL.bits()
            | Self::SYMBOL.bits() | Self::BIGINT.bits();
        const DEFINITE_FALSY = Self::VOID.bits() | Self::UNDEFINED.bits() | Self::NULL.bits();
    }
}

#[derive(Debug, Clone)]
pub enum Type {
    Any,
    Unknown,
    Never,
    Void,
    Undefined,
    Null,
    String,
    Number,
    Boolean,
    Symbol,
    BigInt,
    StringLiteral(String),
    NumberLiteral(f64),
    BooleanLiteral(bool),
    BigIntLiteral(String),
    Object(ObjectType),
    Array(Box<Type>),
    Tuple(Vec<Type>),
    Function(FunctionType),
    Union(Vec<Type>),
    Intersection(Vec<Type>),
    TypeParameter(TypeParameter),
    Conditional(ConditionalType),
    Mapped(MappedType),
    Index(Box<Type>),
    IndexedAccess(IndexedAccessType),
    Reference(TypeReference),
    This,
}

impl Type {
    pub fn flags(&self) -> TypeFlags {
        match self {
            Type::Any => TypeFlags::ANY,
            Type::Unknown => TypeFlags::UNKNOWN,
            Type::Never => TypeFlags::NEVER,
            Type::Void => TypeFlags::VOID,
            Type::Undefined => TypeFlags::UNDEFINED,
            Type::Null => TypeFlags::NULL,
            Type::String => TypeFlags::STRING,
            Type::Number => TypeFlags::NUMBER,
            Type::Boolean => TypeFlags::BOOLEAN,
            Type::Symbol => TypeFlags::SYMBOL,
            Type::BigInt => TypeFlags::BIGINT,
            Type::StringLiteral(_) => TypeFlags::STRING_LITERAL,
            Type::NumberLiteral(_) => TypeFlags::NUMBER_LITERAL,
            Type::BooleanLiteral(_) => TypeFlags::BOOLEAN_LITERAL,
            Type::BigIntLiteral(_) => TypeFlags::BIGINT_LITERAL,
            Type::Object(_) => TypeFlags::OBJECT,
            Type::Array(_) => TypeFlags::ARRAY,
            Type::Tuple(_) => TypeFlags::TUPLE,
            Type::Function(_) => TypeFlags::FUNCTION,
            Type::Union(_) => TypeFlags::UNION,
            Type::Intersection(_) => TypeFlags::INTERSECTION,
            Type::TypeParameter(_) => TypeFlags::TYPE_PARAMETER,
            Type::Conditional(_) => TypeFlags::CONDITIONAL,
            Type::Mapped(_) => TypeFlags::MAPPED,
            Type::Index(_) => TypeFlags::INDEX,
            Type::IndexedAccess(_) => TypeFlags::INDEXED_ACCESS,
            Type::Reference(_) => TypeFlags::OBJECT,
            Type::This => TypeFlags::OBJECT,
        }
    }

    pub fn is_assignable_to(&self, target: &Type) -> bool {
        if matches!(self, Type::Any) { return true; }
        if matches!(target, Type::Any) { return true; }
        if matches!(target, Type::Unknown) { return true; }
        if matches!(self, Type::Never) { return true; }
        if matches!(target, Type::Never) { return false; }
        match (self, target) {
            (Type::String, Type::String) => true,
            (Type::Number, Type::Number) => true,
            (Type::Boolean, Type::Boolean) => true,
            (Type::Void, Type::Void) => true,
            (Type::Undefined, Type::Undefined) => true,
            (Type::Undefined, Type::Void) => true,
            (Type::Null, Type::Null) => true,
            (Type::Symbol, Type::Symbol) => true,
            (Type::BigInt, Type::BigInt) => true,
            (Type::StringLiteral(_), Type::String) => true,
            (Type::NumberLiteral(_), Type::Number) => true,
            (Type::BooleanLiteral(_), Type::Boolean) => true,
            (Type::BigIntLiteral(_), Type::BigInt) => true,
            (Type::StringLiteral(a), Type::StringLiteral(b)) => a == b,
            (Type::NumberLiteral(a), Type::NumberLiteral(b)) => (a - b).abs() < f64::EPSILON,
            (Type::BooleanLiteral(a), Type::BooleanLiteral(b)) => a == b,
            (Type::Array(a), Type::Array(b)) => a.is_assignable_to(b),
            (_, Type::Union(members)) => members.iter().any(|m| self.is_assignable_to(m)),
            (Type::Union(members), _) => members.iter().all(|m| m.is_assignable_to(target)),
            (_, Type::Intersection(members)) => members.iter().all(|m| self.is_assignable_to(m)),
            _ => false,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct ObjectType {
    pub properties: HashMap<String, Property>,
    pub index_signatures: Vec<IndexSignature>,
    pub call_signatures: Vec<FunctionType>,
    pub construct_signatures: Vec<FunctionType>,
}

#[derive(Debug, Clone)]
pub struct Property {
    pub name: String,
    pub ty: Box<Type>,
    pub optional: bool,
    pub readonly: bool,
}

#[derive(Debug, Clone)]
pub struct IndexSignature {
    pub key_type: Box<Type>,
    pub value_type: Box<Type>,
    pub readonly: bool,
}

#[derive(Debug, Clone)]
pub struct FunctionType {
    pub type_parameters: Vec<TypeParameter>,
    pub parameters: Vec<Parameter>,
    pub return_type: Box<Type>,
    pub this_type: Option<Box<Type>>,
}

#[derive(Debug, Clone)]
pub struct Parameter {
    pub name: String,
    pub ty: Box<Type>,
    pub optional: bool,
    pub rest: bool,
}

#[derive(Debug, Clone)]
pub struct TypeParameter {
    pub name: String,
    pub constraint: Option<Box<Type>>,
    pub default: Option<Box<Type>>,
}

#[derive(Debug, Clone)]
pub struct ConditionalType {
    pub check_type: Box<Type>,
    pub extends_type: Box<Type>,
    pub true_type: Box<Type>,
    pub false_type: Box<Type>,
}

#[derive(Debug, Clone)]
pub struct MappedType {
    pub type_parameter: String,
    pub constraint: Box<Type>,
    pub template_type: Box<Type>,
    pub readonly_modifier: Option<bool>,
    pub optional_modifier: Option<bool>,
}

#[derive(Debug, Clone)]
pub struct IndexedAccessType {
    pub object_type: Box<Type>,
    pub index_type: Box<Type>,
}

#[derive(Debug, Clone)]
pub struct TypeReference {
    pub name: String,
    pub type_arguments: Vec<Type>,
}
