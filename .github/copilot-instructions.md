<!-- FlowState DSL Project Guidelines -->

## Project Overview

FlowState is a procedural macro DSL for defining Finite State Machines in Rust. The project consists of:

- **flowstate-macro**: Procedural macro crate with parser and code generation
- **flowstate**: Main library crate that re-exports the macro
- **examples**: Example FSM implementations

## Key Technologies

- Rust 2021 edition
- syn 2.0 (parsing)
- quote 1.0 (code generation)
- proc-macro2 1.0 (token handling)

## Architecture

### Parser (flowstate-macro/src/lib.rs)
- Custom keywords: `flowstate`, `name`, `initial`, `state`, `on`
- AST structures: `Transition`, `StateDefinition`, `FlowStateDefinition`
- Validation: Checks for valid states and transitions at compile time

### Code Generation
- Generates State, Event, and Error enums
- Creates a State Machine struct with transition logic
- Uses O(1) nested match statements for state transitions

## DSL Syntax Rules

```
flowstate! {
    name: MachineName;
    initial: InitialStateName;
    
    state StateName {
        on EventName => NextStateName;
        on AnotherEvent => AnotherState;
    }
}
```

## Guidelines for Modifications

- **Parser changes**: Update AST structures and `Parse` implementations
- **Code generation**: Modify `generate_fsm_code()` function
- **New features**: Add validation in `validate_fsm()` before generation
- **Testing**: Run examples with `cargo run --example <name>`

## Common Tasks

1. **Add new keyword**: Create in `mod keywords`, update parser
2. **Extend generated code**: Modify quote! block in `generate_fsm_code()`
3. **Add validation**: Extend `validate_fsm()` function
4. **Create example**: Add new file in `examples/`

## Testing Strategy

- Compile-time validation via syn error handling
- Runtime tests through examples
- Error cases tested via match expressions
