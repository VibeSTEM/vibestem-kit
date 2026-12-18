//! 从已校验 FSM 文档确定性生成 Rust 转移元数据。
//!
//! 只生成结构元数据（状态 / 事件种类 / guard / 带边 ID 的转移表），不生成
//! 执行引擎；手写行为与生成表的一致性由消费者 crate 的双向结构测试保证。
//! 输出顺序由文档声明顺序决定，不嵌入时间戳或本机路径。
//
// SPDX-License-Identifier: Apache-2.0
// 署名：Yuki Lu

use std::collections::HashSet;
use std::fmt::Write;

use super::{FsmDocument, upper_camel_case};

/// 生成可被 `include!` 进私有模块的 Rust 元数据源码。
pub fn generate_rust(document: &FsmDocument) -> String {
    generate_rust_with_generator(document, "vibestem-dsl-core")
}

/// 按指定生成器名称生成可被 `include!` 进私有模块的 Rust 元数据源码。
pub fn generate_rust_with_generator(document: &FsmDocument, generator: &str) -> String {
    let mut events: Vec<String> = Vec::new();
    let mut seen_events: HashSet<String> = HashSet::new();
    let mut guards: Vec<String> = Vec::new();
    let mut seen_guards: HashSet<String> = HashSet::new();
    let mut rows = String::with_capacity(document.transitions.len() * 96);
    for transition in &document.transitions {
        let event = upper_camel_case(&transition.on);
        if seen_events.insert(event.clone()) {
            events.push(event.clone());
        }
        let _ = write!(
            rows,
            "    Transition {{ id: \"{}\", from: State::{}, on: EventKind::{}, to: State::{}, guard: ",
            transition.id, transition.from, event, transition.to
        );
        match transition.guard.as_deref() {
            Some(value) => {
                let converted = upper_camel_case(value);
                if seen_guards.insert(converted.clone()) {
                    guards.push(converted.clone());
                }
                let _ = writeln!(rows, "Some(Guard::{converted}) }},");
            }
            None => rows.push_str("None },\n"),
        }
    }

    let mut out = String::with_capacity(
        512 + document.states.len() * 64 + events.len() * 48 + guards.len() * 48 + rows.len(),
    );
    let _ = writeln!(
        out,
        "// 有限状态机（FSM）'{}'：由 {generator} 从 .vs 声明确定性生成；",
        document.name
    );
    out.push_str("// 请勿手工修改。\n");
    out.push_str("#[derive(Debug, Clone, Copy, PartialEq, Eq)]\npub(super) enum State {\n");
    for fsm_state in &document.states {
        let _ = writeln!(out, "    {},", fsm_state.name);
    }
    out.push_str(
        "}\n\nimpl State {\n    pub(super) fn name(self) -> &'static str {\n        match self {\n",
    );
    for fsm_state in &document.states {
        let _ = writeln!(
            out,
            "            State::{} => \"{}\",",
            fsm_state.name, fsm_state.name
        );
    }
    out.push_str("        }\n    }\n}\n\n");

    let _ = writeln!(
        out,
        "pub(super) const INITIAL_STATE: State = State::{};\n",
        document.initial
    );

    out.push_str("pub(super) const ALL_STATES: &[State] = &[\n");
    for fsm_state in &document.states {
        let _ = writeln!(out, "    State::{},", fsm_state.name);
    }
    out.push_str("];\n\npub(super) const TERMINAL_STATES: &[State] = &[\n");
    for fsm_state in &document.states {
        if fsm_state.terminal {
            let _ = writeln!(out, "    State::{},", fsm_state.name);
        }
    }
    out.push_str("];\n\n");

    out.push_str("#[derive(Debug, Clone, Copy, PartialEq, Eq)]\npub(super) enum EventKind {\n");
    for event in &events {
        let _ = writeln!(out, "    {event},");
    }
    out.push_str("}\n\nimpl EventKind {\n    pub(super) fn name(self) -> &'static str {\n        match self {\n");
    for event in &events {
        let _ = writeln!(out, "            EventKind::{event} => \"{event}\",");
    }
    out.push_str("        }\n    }\n}\n\npub(super) const ALL_EVENTS: &[EventKind] = &[\n");
    for event in &events {
        let _ = writeln!(out, "    EventKind::{event},");
    }
    out.push_str("];\n\n");

    out.push_str("#[derive(Debug, Clone, Copy, PartialEq, Eq)]\npub(super) enum Guard {\n");
    for guard in &guards {
        let _ = writeln!(out, "    {guard},");
    }
    out.push_str("}\n");
    if !guards.is_empty() {
        out.push_str("\nimpl Guard {\n    pub(super) fn name(self) -> &'static str {\n        match self {\n");
        for guard in &guards {
            let _ = writeln!(out, "            Guard::{guard} => \"{guard}\",");
        }
        out.push_str("        }\n    }\n}\n");
    }

    out.push_str("\n#[derive(Debug, Clone, Copy, PartialEq, Eq)]\npub(super) struct Transition {\n    pub(super) id: &'static str,\n    pub(super) from: State,\n    pub(super) on: EventKind,\n    pub(super) to: State,\n    pub(super) guard: Option<Guard>,\n}\n\npub(super) const TRANSITIONS: &[Transition] = &[\n");
    out.push_str(&rows);
    out.push_str("];\n");
    out
}
