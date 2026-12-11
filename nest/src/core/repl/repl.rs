//! Source: nestjs-upstream/packages/core/repl/repl.ts.

use std::collections::BTreeMap;

use crate::core::metadata::MetadataRegistry;
use crate::core::repl::{REPL_DEFAULT_PROMPT, REPL_INITIALIZED_MESSAGE};
use crate::core::repl::{
    ReplCommand, ReplContext, ReplFunction, ReplObject, assign_to_object,
    define_default_commands_on_repl,
};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReplOptions {
    pub prompt: Option<String>,
    pub ignore_undefined: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReplServer {
    pub context: ReplObject,
    pub commands: BTreeMap<String, ReplCommand>,
    pub prompt: String,
    pub ignore_undefined: bool,
    output: String,
    logs: Vec<String>,
    native_functions: BTreeMap<String, ReplFunction>,
    buffered_commands_cleared: usize,
    prompts_displayed: usize,
    closes_app_on_exit: bool,
    app_closed: bool,
}

impl ReplServer {
    pub fn start(options: ReplOptions) -> Self {
        Self {
            context: ReplObject::default(),
            commands: BTreeMap::new(),
            prompt: options
                .prompt
                .unwrap_or_else(|| REPL_DEFAULT_PROMPT.to_owned()),
            ignore_undefined: options.ignore_undefined.unwrap_or(true),
            output: String::new(),
            logs: Vec::new(),
            native_functions: BTreeMap::new(),
            buffered_commands_cleared: 0,
            prompts_displayed: 0,
            closes_app_on_exit: false,
            app_closed: false,
        }
    }

    pub fn define_command(&mut self, name: impl Into<String>, command: ReplCommand) {
        self.commands.insert(name.into(), command);
    }

    pub fn write_output(&mut self, text: impl AsRef<str>) {
        self.output.push_str(text.as_ref());
    }

    pub fn output(&self) -> &str {
        &self.output
    }

    pub fn logs(&self) -> &[String] {
        &self.logs
    }

    pub fn clear_buffered_command(&mut self) {
        self.buffered_commands_cleared += 1;
    }

    pub fn buffered_commands_cleared(&self) -> usize {
        self.buffered_commands_cleared
    }

    pub fn display_prompt(&mut self) {
        self.prompts_displayed += 1;
    }

    pub fn prompts_displayed(&self) -> usize {
        self.prompts_displayed
    }

    pub fn on_exit_close_application(&mut self) {
        self.closes_app_on_exit = true;
    }

    pub fn exit(&mut self) {
        if self.closes_app_on_exit {
            self.app_closed = true;
        }
    }

    pub fn app_closed(&self) -> bool {
        self.app_closed
    }

    pub fn set_native_functions(&mut self, native_functions: BTreeMap<String, ReplFunction>) {
        self.native_functions = native_functions;
    }

    pub fn run_help_command(&mut self, name: Option<&str>) {
        self.clear_buffered_command();

        if let Some(name) = name {
            if let Some(command) = self.commands.get(name) {
                if !command.help.is_empty() {
                    self.write_output(format!("{}\n", command.help));
                }
            } else if let Some(function) = self.native_functions.get(name) {
                self.write_output(format!("{}\n", function.help_message()));
            } else {
                let help_message = self
                    .context
                    .get_own_property_descriptor(name)
                    .and_then(|descriptor| descriptor.getter.as_deref())
                    .and_then(|getter| getter.strip_suffix(".help"))
                    .and_then(|function_name| self.native_functions.get(function_name))
                    .map(ReplFunction::help_message);
                if let Some(help_message) = help_message {
                    self.write_output(format!("{help_message}\n"));
                }
            }
        } else {
            list_all_commands(self);
            self.write_output("\n\n");
            write_native_functions_help(self);
            self.write_output(
                "\nPress Ctrl+C to abort current expression, Ctrl+D to exit the REPL\n",
            );
        }

        self.display_prompt();
    }
}

pub fn repl(registry: &MetadataRegistry, repl_options: ReplOptions) -> ReplServer {
    let repl_context = ReplContext::from_metadata(registry);
    let mut repl_server = ReplServer::start(repl_options);
    repl_server.logs.push(REPL_INITIALIZED_MESSAGE.to_owned());
    assign_to_object(&mut repl_server.context, repl_context.global_scope());
    repl_server.set_native_functions(repl_context.native_functions().clone());
    define_default_commands_on_repl(&mut repl_server);
    repl_server.on_exit_close_application();
    repl_server
}

fn list_all_commands(repl_server: &mut ReplServer) {
    let commands = repl_server
        .commands
        .iter()
        .map(|(name, command)| (name.clone(), command.help.clone()))
        .collect::<Vec<_>>();
    for (name, help) in commands {
        repl_server.write_output(format!("{name}\t{help}\n"));
    }
}

fn write_native_functions_help(repl_server: &mut ReplServer) {
    let mut definitions = repl_server
        .native_functions
        .values()
        .map(|function| (function.name.clone(), function.description.clone()))
        .collect::<Vec<_>>();
    definitions.sort_by(|a, b| a.0.cmp(&b.0));

    repl_server
        .write_output("You can call .help on any function listed below (e.g.: help.help):\n\n");
    for (name, description) in definitions {
        if description.is_empty() {
            repl_server.write_output(format!("{name}\n"));
        } else {
            repl_server.write_output(format!("{name} - {description}\n"));
        }
    }
}
