mod attributes;
mod cargo;
mod compatibility;
mod conversion;
mod crates;
mod custom_types;
mod error_handling;
mod expressions;
mod ferris_says;
mod flow_of_control;
mod functions;
mod generics;
mod macro_rules;
mod modules;
mod primitives;
mod printing;
mod scoping_rules;
mod std_misc;
mod std_types;
mod testing;
mod traits;
mod types;
mod unsafe_ops;
mod variable_bindings;

fn main() {

    attributes::main();
    cargo::main();
    compatibility::main();
    conversion::main();
    conversion::main();
    crates::main();
    custom_types::main();
    error_handling::main();
    expressions::main();
    ferris_says::main();
    flow_of_control::main();
    functions::main();
    generics::main();
    macro_rules::main();
    modules::main();
    primitives::main();
    printing::main();
    scoping_rules::main();
    std_misc::main();
    std_types::main();
    testing::main();
    traits::main();
    types::main();
    unsafe_ops::main();
    variable_bindings::main();

}
