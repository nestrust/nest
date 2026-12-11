use std::collections::BTreeMap;
pub fn defineDefaultCommandsOnRepl() -> BTreeMap<&'static str, &'static str> {
    BTreeMap::from([
        (".help", "Show REPL options"),
        (".clear", "Reset selected module, context and autocomplete"),
        (".exit", "Exit and close the application"),
    ])
}
pub fn listAllCommands() -> String {
    defineDefaultCommandsOnRepl()
        .iter()
        .map(|(name, description)| format!("{name}\t{description}\n"))
        .collect()
}
