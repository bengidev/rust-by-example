// Debug
//
// This structure cannot be printed either with `fmt::Display` or
// with `fmt::Debug`.
// struct UnPrintable(i32);
//
// The `derive` attribute automatically creates the implementation
// required to make this `struct` printable with `fmt::Debug`.
// #[derive(Debug)]
// struct DebugPrintable(i32);

mod aliasing;
mod aliasing_borrowing;
mod array_slices_match;
mod arrays_and_slices;
mod associated_functions_and_methods;
mod associated_types_generics;
mod binding_match_arms;
mod borrowing;
mod borrowing_mutability;
mod bounds;
mod bounds_generics;
mod capturing_closures;
mod casting;
mod clone_and_copy;
mod closures;
mod closures_as_input_params;
mod coercion;
mod const_global_static;
mod declare_first;
mod derive;
mod diverging_functions;
mod drop;
mod elision;
mod empty_bounds_generics;
mod enum_c_like;
mod enums;
mod enums_destructure_match;
mod explicit_annotation;
mod expressions;
mod for_loop_variants;
mod format_display;
mod formatting;
mod freezing;
mod from_and_into;
mod functions;
mod functions_generics;
mod functions_lifetimes;
mod generics;
mod guards_match_arms;
mod higher_order_functions;
mod if_and_else;
mod if_let_flow;
mod impl_trait;
mod implementation_generics;
mod inference;
mod input_functions;
mod iterator_closures;
mod iterators;
mod let_else_flow;
mod lifetimes;
mod linked_list_enum;
mod literals;
mod literals_and_operators;
mod looping;
mod match_destructure;
mod match_loop;
mod methods;
mod multiple_bounds_generics;
mod mutability;
mod mutable_scoping;
mod nesting_loop_with_labels;
mod new_type_idiom_generics;
mod operator_overloading;
mod output_functions;
mod ownership_and_moves;
mod partial_moves;
mod phantom_type_parameters_generics;
mod pointers_ref_match;
mod primitives;
mod prints;
mod raai_scoping;
mod rary;
mod returning_from_loops;
mod returning_with_dyn;
mod scope_and_shadowing;
mod searching_iterator_cloures;
mod static_lifetimes;
mod struct_visibility;
mod structs;
mod structs_lifetimes;
mod structs_match_arms;
mod super_and_self;
mod supertraits;
mod test_case_phantom_type_generics;
mod the_ref_pattern;
mod to_and_from_strings;
mod trait_requirements_generics;
mod traits;
mod traits_generics;
mod traits_lifetimes;
mod tryfrom_and_tryinto;
mod tuples;
mod type_anonimity;
mod use_declaration;
mod use_use;
mod variable_bindings;
mod visibility;
mod where_clauses_generics;
mod while_let_flow;
mod while_to_loop;

use std::fmt::{self, Display};

fn main() {
    // Comments
    //
    //code comments

    /// doc comments

    // ===============================================================

    // Hello worlds!
    //
    println!("Hello, world!");
    println!("I'm a Rustacean!");

    rary::public_function();
    rary::indirect_access();

    prints::describe();
    format_display::describe();
    formatting::describe();
    primitives::describe();
    literals_and_operators::describe();
    tuples::describe();
    arrays_and_slices::describe();
    structs::describe();
    enums::describe();
    use_use::describe();
    enum_c_like::describe();
    linked_list_enum::describe();
    const_global_static::describe();
    variable_bindings::describe();
    mutability::describe();
    scope_and_shadowing::scope_and_shadowing();
    declare_first::describe();
    freezing::describe();
    casting::describe();
    literals::describe();
    inference::describe();
    aliasing::describe();
    from_and_into::describe();
    tryfrom_and_tryinto::describe();
    to_and_from_strings::describe();
    expressions::describe();
    if_and_else::describe();
    looping::describe();
    nesting_loop_with_labels::describe();
    returning_from_loops::describe();
    while_to_loop::describe();
    for_loop_variants::describe();
    match_loop::describe();
    match_destructure::describe();
    array_slices_match::describe();
    enums_destructure_match::describe();
    pointers_ref_match::describe();
    structs_match_arms::describe();
    guards_match_arms::describe();
    binding_match_arms::describe();
    if_let_flow::describe();
    let_else_flow::describe();
    while_let_flow::describe();
    functions::describe();
    associated_functions_and_methods::describe();
    closures::describe();
    capturing_closures::describe();
    closures_as_input_params::describe();
    type_anonimity::describe();
    input_functions::describe();
    output_functions::describe();
    iterator_closures::describe();
    searching_iterator_cloures::describe();
    higher_order_functions::describe();
    diverging_functions::describe();
    visibility::describe();
    struct_visibility::describe();
    use_declaration::describe();
    super_and_self::describe();
    generics::describe();
    implementation_generics::describe();
    traits_generics::descriibe();
    bounds_generics::describe();
    empty_bounds_generics::describe();
    multiple_bounds_generics::describe();
    where_clauses_generics::describe();
    new_type_idiom_generics::describe();
    trait_requirements_generics::describe();
    associated_types_generics::describe();
    phantom_type_parameters_generics::describe();
    test_case_phantom_type_generics::describe();
    raai_scoping::describe();
    ownership_and_moves::describe();
    mutable_scoping::describe();
    partial_moves::describe();
    borrowing::describe();
    borrowing_mutability::describe();
    aliasing_borrowing::describe();
    the_ref_pattern::describe();
    lifetimes::describe();
    explicit_annotation::describe();
    functions_lifetimes::describe();
    methods::describe();
    structs_lifetimes::describe();
    traits_lifetimes::describe();
    bounds::describe();
    coercion::describe();
    static_lifetimes::describe();
    elision::describe();
    traits::describe();
    derive::describe();
    returning_with_dyn::describe();
    operator_overloading::describe();
    drop::describe();
    iterators::describe();
    impl_trait::describe();
    clone_and_copy::describe();
    supertraits::describe();
}
