module.exports = grammar({
  name: 'tvg',

  extras: $ => [
    /\s/,
    $.comment,
  ],

  conflicts: $ => [
    [$._statement, $._expression],
    [$._expression, $.argument],
    [$.property, $.argument],
    [$.component_call, $._expression],
    [$.component_call, $.content_interpolation],
    [$.block, $.object],
    [$._expression, $.property],
    [$._type, $._expression],
    [$.component_call],
    [$.directive_call, $.component_call],
    [$.return_statement],
  ],

  rules: {
    source_file: $ => repeat($._statement),

    comment: $ => token(choice(
      seq('//', /.*/),
      seq('/*', /[^*]*\*+([^/*][^*]*\*+)*/, '/'),
    )),

    _statement: $ => choice(
      $.import_statement,
      $.use_statement,
      $.export_diagram,
      $.component_def,
      $.interface_declaration,
      $.type_alias_declaration,
      $.component_call,
      $.variable_declaration,
      $.for_statement,
      $.if_statement,
      $.function_declaration,
      $.return_statement,
      $.directive_call,
      $.expression_statement,
    ),

    import_statement: $ => seq(
      'import',
      choice(
        seq(
          choice(
            $.identifier,
            seq('*', 'as', $.identifier),
            seq('{', commaSep(choice($.identifier, seq($.identifier, 'as', $.identifier))), '}'),
            seq($.identifier, ',', seq('{', commaSep(choice($.identifier, seq($.identifier, 'as', $.identifier))), '}'))
          ),
          'from',
          $.string
        ),
        $.string
      ),
      optional(';')
    ),

    use_statement: $ => seq(
      'use',
      field('library', $.identifier),
      optional(seq('as', field('alias', $.identifier))),
      optional(';'),
    ),

    interface_declaration: $ => seq(
      optional('export'),
      'interface',
      field('name', $.identifier),
      optional($.type_parameters),
      field('body', $.interface_body),
    ),

    interface_body: $ => seq('{', repeat($.property_signature), '}'),

    property_signature: $ => seq(
      field('name', $.identifier),
      optional('?'),
      optional(seq(':', field('type', $._type))),
      optional(choice(';', ',')),
    ),

    type_alias_declaration: $ => seq(
      optional('export'),
      'type',
      field('name', $.identifier),
      optional($.type_parameters),
      '=',
      field('value', $._type),
      optional(';'),
    ),

    _type: $ => choice(
      $.identifier,
      $.predefined_type,
      $.generic_type,
      $.array_type,
      $.object_type,
      $.union_type,
    ),

    predefined_type: $ => choice('number', 'string', 'boolean', 'any', 'void', 'color', 'object'),

    generic_type: $ => seq($.identifier, '<', commaSep1($._type), '>'),

    array_type: $ => seq($._type, '[]'),

    object_type: $ => seq('{', repeat($.property_signature), '}'),

    union_type: $ => prec.left(seq($._type, '|', $._type)),

    type_parameters: $ => seq('<', commaSep1($.identifier), '>'),

    export_diagram: $ => seq(
      'export', 'default', 'svg',
      field('name', $.identifier),
      field('parameters', $.parameter_list),
      field('body', $.block),
    ),

    component_def: $ => seq(
      'svg',
      field('name', $.identifier),
      field('parameters', $.parameter_list),
      field('body', $.block),
    ),

    parameter_list: $ => seq(
      '(',
      commaSep(choice($.identifier, $.object_pattern)),
      ')',
    ),

    object_pattern: $ => seq(
      '{',
      commaSep($.parameter_property),
      '}',
    ),

    parameter_property: $ => seq(
      field('name', $.identifier),
      optional(seq(':', field('type', $._type))),
    ),

    block: $ => seq(
      '{',
      repeat($._statement),
      '}',
    ),

    component_call: $ => prec.right(seq(
      field('name', $.component_identifier),
      optional(field('arguments', $.argument_list)),
      optional(field('ref', $.ref_tag)),
      optional(field('content', choice($.content_block, $.block))),
      optional(field('ref_after', $.ref_tag)),
    )),

    directive_keyword: $ => token('#set'),

    directive_call: $ => prec(20, seq(
      $.directive_keyword,
      field('target', $.identifier),
      field('arguments', $.argument_list),
    )),

    argument_list: $ => seq(
      '(',
      commaSep($.argument),
      ')',
    ),

    argument: $ => choice(
      seq(field('name', $.identifier), ':', field('value', $._expression)),
      $._expression,
    ),

    content_block: $ => seq(
      '[',
      repeat(choice(
        $.content_block,
        $.typst_macro,
        $.component_call,
        $.content_interpolation,
        $.math_expression,
        $.string,
        $.content_text,
      )),
      ']',
    ),

    content_interpolation: $ => prec.right(5, seq('#', $._expression)),

    content_text: $ => token(prec(-1, /[^#$\[\]<]+/)),

    ref_tag: $ => seq('<', field('name', $.identifier), '>'),

    variable_declaration: $ => seq(
      optional('export'),
      choice('const', 'let', 'var'),
      commaSep1($.variable_declarator),
    ),

    variable_declarator: $ => seq(
      field('name', choice($.identifier, $.object_pattern, $.array_pattern)),
      optional(seq(':', field('type', $._type))),
      optional(seq('=', field('value', $._expression))),
    ),

    array_pattern: $ => seq('[', commaSep($.identifier), ']'),

    for_statement: $ => seq(
      'for', '(',
      choice(
        seq(choice($.variable_declaration, $._expression), ';', optional($._expression), ';', optional($._expression)),
        seq(choice('const', 'let', 'var'), $.identifier, choice('of', 'in'), $._expression),
      ),
      ')',
      field('body', choice($.block, $._statement)),
    ),

    if_statement: $ => prec.right(seq(
      'if', '(', field('condition', $._expression), ')',
      field('consequence', choice($.block, $._statement)),
      optional(seq('else', field('alternative', choice($.block, $._statement)))),
    )),

    function_declaration: $ => seq(
      optional('export'),
      'function',
      field('name', $.identifier),
      field('parameters', $.parameter_list),
      field('body', $.block),
    ),

    return_statement: $ => seq('return', optional($._expression), optional(';')),

    expression_statement: $ => prec(-1, seq($._expression, optional(';'))),

    _expression: $ => choice(
      $.typst_macro,
      $.component_call,
      $.content_interpolation,
      $.math_expression,
      $.assignment_expression,
      $.binary_expression,
      $.unary_expression,
      $.update_expression,
      $.member_expression,
      $.call_expression,
      $.parenthesized_expression,
      $.array,
      $.object,
      $.at_ref,
      $.identifier,
      $.number,
      $.string,
      $.hex_color,
      $.boolean,
    ),

    assignment_expression: $ => prec.right(0, seq(
      field('left', $._expression),
      field('operator', choice('=', '+=', '-=', '*=', '/=')),
      field('right', $._expression),
    )),

    update_expression: $ => prec.left(4, choice(
      seq(field('argument', $._expression), field('operator', choice('++', '--'))),
      seq(field('operator', choice('++', '--')), field('argument', $._expression)),
    )),

    math_expression: $ => choice(
      seq('$$', field('content', repeat(choice(/[^$]+/, /\$[^$]/))), '$$'),
      seq('$', field('content', repeat(choice(/[^$]+/, /\\[$]/))), '$'),
    ),

    typst_macro: $ => prec(10, seq(
      '#typst!',
      field('content', $.typst_block),
    )),

    typst_block: $ => seq(
      '{',
      repeat(choice(/[^{}]/, $.typst_block)),
      '}',
    ),

    at_ref: $ => prec.right(seq('@', $.identifier, repeat(seq('.', $.identifier)))),

    binary_expression: $ => prec.left(1, seq(
      field('left', $._expression),
      field('operator', choice('+', '-', '*', '/', '%', '==', '===', '!=', '!==', '<', '>', '<=', '>=', '&&', '||')),
      field('right', $._expression),
    )),

    unary_expression: $ => prec(2, seq(
      field('operator', choice('-', '+', '!', 'typeof')),
      field('argument', $._expression),
    )),

    member_expression: $ => prec(3, seq(
      field('object', $._expression),
      choice(
        seq('.', field('property', $.identifier)),
        seq('[', field('property', $._expression), ']'),
      ),
    )),

    call_expression: $ => prec(3, seq(
      field('function', $._expression),
      field('arguments', $.argument_list),
    )),

    parenthesized_expression: $ => seq('(', $._expression, ')'),

    array: $ => seq('[', commaSep($._expression), ']'),

    object: $ => seq('{', commaSep($.property), '}'),

    property: $ => choice(
      seq(field('key', choice($.identifier, $.string)), ':', field('value', $._expression)),
      $.identifier,
    ),

    identifier: $ => /[a-zA-Z_$][a-zA-Z0-9_$]*/,

    number: $ => /\d+(\.\d+)?(pt|px|em|rem)?/,

    string: $ => choice(
      seq('"', /[^"\\]*(?:\\.[^"\\]*)*/, '"'),
      seq("'", /[^'\\]*(?:\\.[^'\\]*)*/, "'"),
      seq('`', /[^`\\]*(?:\\.[^`\\]*)*/, '`'),
    ),

    hex_color: $ => /#[0-9a-fA-F]{3,8}/,

    component_identifier: $ => /#[a-zA-Z_$][a-zA-Z0-9_$.]*/,

    boolean: $ => choice('true', 'false'),
  },
});

function commaSep(rule) {
  return optional(commaSep1(rule));
}

function commaSep1(rule) {
  return seq(rule, repeat(seq(',', rule)));
}
