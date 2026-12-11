//! Structured control-flow outcomes for HIR (M06/DO008).
//!
//! Outcomes are conservative: `normal` means the construct can reach the next
//! statement; `returns`, `breaks`, `continues` and `diverges` describe exits.

use crate::hir::{HirBlock, HirElseBranch, HirExpr, HirExprKind, HirStmt};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Flow {
    pub normal: bool,
    pub returns: bool,
    pub breaks: bool,
    pub continues: bool,
    pub diverges: bool,
}

impl Flow {
    pub const fn normal() -> Self {
        Self {
            normal: true,
            returns: false,
            breaks: false,
            continues: false,
            diverges: false,
        }
    }

    pub const fn return_() -> Self {
        Self {
            normal: false,
            returns: true,
            breaks: false,
            continues: false,
            diverges: false,
        }
    }

    pub const fn break_() -> Self {
        Self {
            normal: false,
            returns: false,
            breaks: true,
            continues: false,
            diverges: false,
        }
    }

    pub const fn continue_() -> Self {
        Self {
            normal: false,
            returns: false,
            breaks: false,
            continues: true,
            diverges: false,
        }
    }

    pub fn merge(self, other: Self) -> Self {
        Self {
            normal: self.normal || other.normal,
            returns: self.returns || other.returns,
            breaks: self.breaks || other.breaks,
            continues: self.continues || other.continues,
            diverges: self.diverges || other.diverges,
        }
    }
}

pub fn block_flow(block: &HirBlock) -> Flow {
    let mut flow = Flow::normal();
    for statement in &block.statements {
        if !flow.normal {
            break;
        }
        let statement_flow = statement_flow(statement);
        flow.normal = statement_flow.normal;
        flow.returns |= statement_flow.returns;
        flow.breaks |= statement_flow.breaks;
        flow.continues |= statement_flow.continues;
        flow.diverges |= statement_flow.diverges;
    }
    flow
}

pub fn statement_flow(statement: &HirStmt) -> Flow {
    match statement {
        HirStmt::Return(_) => Flow::return_(),
        HirStmt::Break(_) => Flow::break_(),
        HirStmt::Continue(_) => Flow::continue_(),
        HirStmt::Block(block) => block_flow(block),
        HirStmt::If(statement) => {
            let then_flow = block_flow(&statement.then_block);
            let else_flow = match &statement.else_branch {
                Some(HirElseBranch::Block(block)) => block_flow(block),
                Some(HirElseBranch::If(nested)) => statement_flow(&HirStmt::If((**nested).clone())),
                None => Flow::normal(),
            };
            then_flow.merge(else_flow)
        }
        HirStmt::While(statement) => loop_flow(Some(&statement.condition), &statement.body, None),
        HirStmt::For(statement) => loop_flow(
            statement.condition.as_ref(),
            &statement.body,
            statement.update.as_ref().map(|_| ()),
        ),
        HirStmt::DoWhile(statement) => do_while_flow(statement),
        HirStmt::SimplifiedLoop(statement) => simplified_loop_flow(statement),
        HirStmt::Define(_) | HirStmt::Assign(_) | HirStmt::Display(_) | HirStmt::Expression(_) => {
            Flow::normal()
        }
    }
}

pub fn block_can_complete(block: &HirBlock) -> bool {
    block_flow(block).normal
}

pub fn statement_can_complete(statement: &HirStmt) -> bool {
    statement_flow(statement).normal
}

pub fn block_guarantees_return(block: &HirBlock) -> bool {
    let flow = block_flow(block);
    !flow.normal && flow.returns && !flow.breaks && !flow.continues
}

pub fn condition_always_true(condition: Option<&HirExpr>) -> bool {
    matches!(
        condition.map(|condition| &condition.kind),
        Some(HirExprKind::BooleanLiteral { value: true })
    )
}

fn loop_flow(condition: Option<&HirExpr>, body: &HirBlock, _update: Option<()>) -> Flow {
    let body_flow = block_flow(body);
    let always_true = condition.is_none() || condition_always_true(condition);
    Flow {
        // A loop can be skipped or exited through break. A literal-true loop
        // without break provably does not reach the next statement.
        normal: !always_true || body_flow.breaks,
        returns: body_flow.returns,
        breaks: false,
        continues: false,
        diverges: always_true && !body_flow.breaks,
    }
}

fn simplified_loop_flow(statement: &crate::hir::HirSimplifiedLoop) -> Flow {
    let body_flow = block_flow(&statement.body);
    // Conservative: the loop can reach the next statement even when the body
    // returns on every analyzed path. This avoids relying on C to prove that
    // `for (;;)` cannot exit and keeps a required trailing return visible.
    Flow {
        normal: true,
        returns: body_flow.returns,
        breaks: false,
        continues: false,
        diverges: false,
    }
}

fn do_while_flow(statement: &crate::hir::HirDoWhile) -> Flow {
    let body_flow = block_flow(&statement.body);
    let always_true = condition_always_true(Some(&statement.condition));
    if body_flow.breaks {
        return Flow {
            normal: true,
            returns: body_flow.returns,
            breaks: false,
            continues: false,
            diverges: false,
        };
    }
    if body_flow.normal || body_flow.continues {
        return Flow {
            normal: !always_true,
            returns: body_flow.returns,
            breaks: false,
            continues: false,
            diverges: always_true,
        };
    }
    Flow {
        normal: false,
        returns: body_flow.returns,
        breaks: false,
        continues: false,
        diverges: !body_flow.returns,
    }
}
