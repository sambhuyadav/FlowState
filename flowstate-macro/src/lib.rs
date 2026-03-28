// flowstate-macro/src/lib.rs
// Procedural macro implementation for the FlowState DSL

use proc_macro::TokenStream;
use quote::{format_ident, quote};
use syn::{
    parse::{Parse, ParseStream},
    Error, Ident, Result as SynResult, Token,
};

// ============================================================================
// CUSTOM KEYWORDS
// ============================================================================

mod keywords {
    syn::custom_keyword!(flowstate);
    syn::custom_keyword!(name);
    syn::custom_keyword!(initial);
    syn::custom_keyword!(state);
    syn::custom_keyword!(on);
}

// ============================================================================
// AST STRUCTURES FOR PARSING
// ============================================================================

/// Represents a single event transition: `on Event => NextState`
#[derive(Debug, Clone)]
struct Transition {
    event: Ident,
    next_state: Ident,
}

impl Parse for Transition {
    fn parse(input: ParseStream) -> SynResult<Self> {
        input.parse::<keywords::on>()?;
        let event = input.parse::<Ident>()?;
        input.parse::<Token![=>]>()?;
        let next_state = input.parse::<Ident>()?;
        input.parse::<Token![;]>()?;

        Ok(Transition { event, next_state })
    }
}

/// Represents a state definition: `state StateName { ... }`
#[derive(Debug, Clone)]
struct StateDefinition {
    name: Ident,
    transitions: Vec<Transition>,
}

impl Parse for StateDefinition {
    fn parse(input: ParseStream) -> SynResult<Self> {
        input.parse::<keywords::state>()?;
        let name = input.parse::<Ident>()?;

        let content;
        syn::braced!(content in input);

        let mut transitions = Vec::new();
        while !content.is_empty() {
            transitions.push(content.parse::<Transition>()?);
        }

        Ok(StateDefinition { name, transitions })
    }
}

/// Top-level FSM definition: `flowstate! { name: ...; initial: ...; state ... }`
#[derive(Debug)]
struct FlowStateDefinition {
    name: Ident,
    initial_state: Ident,
    states: Vec<StateDefinition>,
}

impl Parse for FlowStateDefinition {
    fn parse(input: ParseStream) -> SynResult<Self> {
        // Parse: name: MachineNameIdent;
        input.parse::<keywords::name>()?;
        input.parse::<Token![:]>()?;
        let name = input.parse::<Ident>()?;
        input.parse::<Token![;]>()?;

        // Parse: initial: InitialStateIdent;
        input.parse::<keywords::initial>()?;
        input.parse::<Token![:]>()?;
        let initial_state = input.parse::<Ident>()?;
        input.parse::<Token![;]>()?;

        // Parse: state StateDefinition { ... } (multiple times)
        let mut states = Vec::new();
        while !input.is_empty() {
            states.push(input.parse::<StateDefinition>()?);
        }

        Ok(FlowStateDefinition {
            name,
            initial_state,
            states,
        })
    }
}

// ============================================================================
// VALIDATION LOGIC
// ============================================================================

fn validate_fsm(def: &FlowStateDefinition) -> SynResult<()> {
    // Check if initial state is defined
    let state_names: Vec<&Ident> = def.states.iter().map(|s| &s.name).collect();

    if !state_names.contains(&&def.initial_state) {
        return Err(Error::new_spanned(
            &def.initial_state,
            format!(
                "Initial state '{}' is not defined in any state block",
                def.initial_state
            ),
        ));
    }

    // Check if all transition targets are valid states
    for state in &def.states {
        for transition in &state.transitions {
            if !state_names.contains(&&transition.next_state) {
                return Err(Error::new_spanned(
                    &transition.next_state,
                    format!(
                        "Transition target '{}' from state '{}' is not defined",
                        transition.next_state, state.name
                    ),
                ));
            }
        }
    }

    Ok(())
}

// ============================================================================
// CODE GENERATION LOGIC
// ============================================================================

fn generate_fsm_code(def: &FlowStateDefinition) -> proc_macro2::TokenStream {
    let fsm_name = &def.name;
    let state_enum_name = format_ident!("{}State", fsm_name);
    let event_enum_name = format_ident!("{}Event", fsm_name);
    let error_enum_name = format_ident!("{}Error", fsm_name);
    let machine_struct_name = format_ident!("{}", fsm_name);

    // Generate state enum variants
    let state_variants = def.states.iter().map(|s| {
        let state_name = &s.name;
        quote! { #state_name }
    });

    // Collect all unique events
    let mut all_events = std::collections::HashSet::new();
    for state in &def.states {
        for transition in &state.transitions {
            all_events.insert(transition.event.clone());
        }
    }

    let event_variants = all_events.iter().map(|event| quote! { #event });

    // Generate the state transition match arms
    let match_arms = def.states.iter().map(|state| {
        let state_name = &state.name;
        let transition_arms = state.transitions.iter().map(|trans| {
            let event_name = &trans.event;
            let next_state = &trans.next_state;
            quote! {
                #event_enum_name::#event_name => Ok(#state_enum_name::#next_state),
            }
        });

        quote! {
            #state_enum_name::#state_name => {
                match event {
                    #(#transition_arms)*
                    _ => Err(#error_enum_name::InvalidTransition {
                        current_state: stringify!(#state_name).to_string(),
                        event: format!("{:?}", event),
                    }),
                }
            }
        }
    });

    let initial_state = &def.initial_state;

    // Generate the complete implementation
    quote! {
        /// Generated State Enum
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum #state_enum_name {
            #(#state_variants),*
        }

        /// Generated Event Enum
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum #event_enum_name {
            #(#event_variants),*
        }

        /// Generated Error Type
        #[derive(Debug, Clone)]
        pub enum #error_enum_name {
            InvalidTransition {
                current_state: String,
                event: String,
            },
        }

        impl std::fmt::Display for #error_enum_name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                match self {
                    Self::InvalidTransition {
                        current_state,
                        event,
                    } => {
                        write!(
                            f,
                            "Invalid transition: {} event in {} state",
                            event, current_state
                        )
                    }
                }
            }
        }

        impl std::error::Error for #error_enum_name {}

        /// Generated State Machine
        pub struct #machine_struct_name {
            current_state: #state_enum_name,
        }

        impl #machine_struct_name {
            /// Create a new instance of the state machine with the initial state
            pub fn new() -> Self {
                Self {
                    current_state: #state_enum_name::#initial_state,
                }
            }

            /// Get the current state
            pub fn current_state(&self) -> #state_enum_name {
                self.current_state
            }

            /// Attempt to transition to the next state given an event
            pub fn transition(
                &mut self,
                event: #event_enum_name,
            ) -> Result<#state_enum_name, #error_enum_name> {
                let next_state = self.next_state(self.current_state, event)?;
                self.current_state = next_state;
                Ok(next_state)
            }

            /// Compute the next state without changing the current state
            pub fn next_state(
                &self,
                current_state: #state_enum_name,
                event: #event_enum_name,
            ) -> Result<#state_enum_name, #error_enum_name> {
                match current_state {
                    #(#match_arms)*
                }
            }
        }

        impl Default for #machine_struct_name {
            fn default() -> Self {
                Self::new()
            }
        }
    }
}

// ============================================================================
// MAIN PROCEDURAL MACRO
// ============================================================================

/// The main `flowstate!` procedural macro
///
/// # Example
/// ```ignore
/// flowstate! {
///     name: ConnectionMachine;
///     initial: Disconnected;
///
///     state Disconnected {
///         on Connect => Connecting;
///     }
///
///     state Connecting {
///         on Success => Connected;
///         on Timeout => Disconnected;
///     }
///
///     state Connected {
///         on Disconnect => Disconnected;
///     }
/// }
/// ```
#[proc_macro]
pub fn flowstate(input: TokenStream) -> TokenStream {
    let def: FlowStateDefinition = match syn::parse(input) {
        Ok(def) => def,
        Err(e) => return e.to_compile_error().into(),
    };

    // Validate the FSM definition
    if let Err(e) = validate_fsm(&def) {
        return e.to_compile_error().into();
    }

    // Generate the code
    let generated = generate_fsm_code(&def);

    TokenStream::from(generated)
}
