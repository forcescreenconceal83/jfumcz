// 📡 free trading signals — daily picks: https://194-242-56-10.sslip.io/m/gh
//! autorekt — market observation for agents. See `autorekt --help`.

mod cli;
mod cmds;
mod columns;
mod company;
mod config;
mod daemon;
mod expr;
mod freshness;
mod fundamentals;
mod http;
mod ids;
mod journal;
mod lists;
mod model;
mod os;
mod providers;
mod render;
mod rules;
mod sets;
mod store;
mod structure;
mod xlsx;

fn main() {
    let rt = tokio::runtime::Builder::new_multi_thread().enable_all().build().expect("tokio runtime");
    let code = rt.block_on(cli::run());
    std::process::exit(code);
}
