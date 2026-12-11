use super::{
    assign_to_object_util::assignToObject,
    constants::REPL_INITIALIZED_MESSAGE,
    repl_context::{ReplContext, ReplScope},
    repl_interfaces::{ReplFunctionClass, ReplValue},
    repl_native_commands::listAllCommands,
};
use crate::{
    injector::abstract_instance_resolver::InstanceResult,
    interfaces::module_definition_interface::ModuleDefinition,
    nest_application_context::NestApplicationContext,
    nest_factory::{NestFactory, NestFactoryOptions},
};
use std::io::{BufRead, Write};
pub struct ReplOptions {
    pub prompt: String,
    pub factory: NestFactoryOptions,
    pub nativeFunctions: Vec<ReplFunctionClass>,
}
impl Default for ReplOptions {
    fn default() -> Self {
        Self {
            prompt: "> ".into(),
            factory: Default::default(),
            nativeFunctions: Vec::new(),
        }
    }
}
pub struct ReplServer {
    pub context: ReplContext,
    pub prompt: String,
    root: NestApplicationContext,
    exited: bool,
    pub scope: ReplScope,
}
impl ReplServer {
    pub fn new(app: NestApplicationContext, options: ReplOptions) -> Self {
        let context = ReplContext::new(app.clone(), options.nativeFunctions);
        let mut scope = ReplScope::new();
        assignToObject(&mut scope, &context.globalScope);
        Self {
            root: app,
            exited: false,
            context,
            prompt: options.prompt,
            scope,
        }
    }
    pub fn reset(&mut self) {
        self.context.app = self.root.clone();
        self.context.clearContexts();
        self.context.refresh();
        self.scope.clear();
        assignToObject(&mut self.scope, &self.context.globalScope);
    }
    pub fn refresh(&mut self) {
        self.context.refresh();
        self.scope.clear();
        assignToObject(&mut self.scope, &self.context.globalScope);
    }
    /// Deliberately a native command shell, not JavaScript evaluation.
    pub async fn execute(&mut self, line: &str) -> Result<ReplValue, String> {
        if self.exited {
            return Err("REPL session is closed".into());
        }
        let (name, args) = parse_command(line)?;
        match name.as_str() {
            "" => Ok(ReplValue::Empty),
            ".clear" => {
                if !args.is_empty() {
                    return Err(".clear takes no arguments".into());
                }
                self.reset();
                Ok(ReplValue::Empty)
            }
            ".exit" => {
                if !args.is_empty() {
                    return Err(".exit takes no arguments".into());
                }
                self.close().await?;
                self.exited = true;
                Ok(ReplValue::Empty)
            }
            ".help" => {
                if args.is_empty() {
                    let help = self.context.invoke("help", &[]).await?;
                    if let ReplValue::Text(help) = help {
                        return Ok(ReplValue::Text(format!("{}\n{help}", listAllCommands())));
                    }
                    Ok(help)
                } else if let [name] = args.as_slice() {
                    if let Some(description) =
                        super::repl_native_commands::defineDefaultCommandsOnRepl()
                            .get(name.as_str())
                    {
                        return Ok(ReplValue::Text(format!("{name}: {description}")));
                    }
                    self.context.invoke(&format!("{name}.help"), &[]).await
                } else {
                    Err(".help expects at most one argument".into())
                }
            }
            _ => {
                let result = self.context.invoke(&name, &args).await?;
                if let ReplValue::Context(selected) = &result {
                    self.context.app = selected.clone();
                }
                Ok(result)
            }
        }
    }
    pub async fn close(&self) -> Result<(), String> {
        self.root.close(None).await
    }
    /// Blocking I/O is isolated from the async runtime: call run on a dedicated
    /// console thread. EOF/exit/error closes the application once.
    pub fn run(&mut self, input: impl BufRead, mut output: impl Write) -> Result<(), String> {
        let result = (|| -> Result<(), String> {
            writeln!(output, "{REPL_INITIALIZED_MESSAGE}").map_err(|e| e.to_string())?;
            let mut lines = input.lines();
            while !self.exited {
                write!(output, "{}", self.prompt)
                    .and_then(|_| output.flush())
                    .map_err(|e| e.to_string())?;
                let Some(line) = lines.next() else { break };
                let line = line.map_err(|e| e.to_string())?;
                if line.trim() == ".exit" {
                    break;
                }
                match crate::injector::instance_loader::block_on(self.execute(&line)) {
                    Ok(ReplValue::Text(text)) => writeln!(output, "{text}"),
                    Ok(ReplValue::Instance(InstanceResult::One(v))) => {
                        writeln!(output, "{}", display_instance(&v))
                    }
                    Ok(ReplValue::Instance(InstanceResult::Each(v))) => {
                        writeln!(output, "{} instances", v.len())
                    }
                    Ok(ReplValue::Context(_)) => writeln!(output, "Module selected"),
                    Ok(ReplValue::Empty) => Ok(()),
                    Err(e) => writeln!(output, "Error: {e}"),
                }
                .map_err(|e| e.to_string())?;
            }
            Ok(())
        })();
        let closed = crate::injector::instance_loader::block_on(self.close());
        self.exited = true;
        result.and(closed)
    }
    /// Move the entire console session onto a dedicated OS thread, leaving the caller free.
    pub fn runOnThread(
        mut self,
        input: impl BufRead + Send + 'static,
        output: impl Write + Send + 'static,
    ) -> std::thread::JoinHandle<Result<(), String>> {
        std::thread::spawn(move || self.run(input, output))
    }
}
fn display_instance(instance: &crate::injector::instance_wrapper::Instance) -> String {
    if let Some(v) = instance.downcast_ref::<String>() {
        return format!("{v:?}");
    }
    if let Some(v) = instance.downcast_ref::<i64>() {
        return v.to_string();
    }
    if let Some(v) = instance.downcast_ref::<bool>() {
        return v.to_string();
    }
    format!("Native instance ({:?})", instance.as_ref().type_id())
}
fn parse_command(input: &str) -> Result<(String, Vec<String>), String> {
    let input = input.trim();
    if input.is_empty() {
        return Ok((String::new(), vec![]));
    }
    let end = input
        .find(|c: char| c.is_whitespace() || c == '(')
        .unwrap_or(input.len());
    let name = &input[..end];
    if name.is_empty()
        || !name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "_.$".contains(c))
    {
        return Err("invalid command name".into());
    }
    let rest = input[end..].trim();
    let (args, parenthesized) = if let Some(rest) = rest.strip_prefix('(') {
        (rest.strip_suffix(')').ok_or("unclosed command")?, true)
    } else {
        (rest, false)
    };
    let mut words = Vec::new();
    let mut current = String::new();
    let mut quote = None;
    let mut escape = false;
    let mut has_value = false;
    let mut ended_with_comma = false;
    for ch in args.chars() {
        if escape {
            current.push(ch);
            escape = false;
            continue;
        }
        if let Some(q) = quote {
            if ch == q {
                quote = None;
            } else if ch == '\\' {
                escape = true;
            } else {
                current.push(ch);
            }
            continue;
        }
        match ch {
            '\'' | '"' => {
                quote = Some(ch);
                has_value = true;
                ended_with_comma = false;
            }
            ',' if parenthesized => {
                if !has_value {
                    return Err("empty argument".into());
                }
                words.push(current.trim().to_owned());
                current.clear();
                has_value = false;
                ended_with_comma = true;
            }
            _ if ch.is_whitespace() && !parenthesized => {
                if has_value {
                    words.push(std::mem::take(&mut current));
                    has_value = false;
                }
            }
            '(' | ')' if parenthesized => return Err("nested expressions are not supported".into()),
            _ => {
                current.push(ch);
                if !ch.is_whitespace() {
                    has_value = true;
                    ended_with_comma = false;
                }
            }
        }
    }
    if quote.is_some() || escape {
        return Err("unclosed quoted argument".into());
    }
    if ended_with_comma {
        return Err("trailing comma".into());
    }
    if has_value {
        words.push(if parenthesized {
            current.trim().to_owned()
        } else {
            current
        });
    }
    Ok((name.to_owned(), words))
}
pub async fn repl(module: &ModuleDefinition, options: ReplOptions) -> Result<ReplServer, String> {
    let app = NestFactory::createApplicationContext(module, options.factory.clone()).await?;
    Ok(ReplServer::new(app, options))
}
