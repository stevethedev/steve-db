use crate::{
    compiler::parser::Joinable,
    data::{Expression, Identifier, Instruction},
};

pub fn generate(
    instructions: &mut Vec<Instruction>,
    database: Option<String>,
    table: String,
    columns: Option<Vec<Identifier>>,
    joins: Vec<Joinable>,
    filter: Option<Expression>,
) {
    instructions.push(Instruction::Read { database, table });
    joins.into_iter().for_each(|join| {
        instructions.push(Instruction::Push);
        match join {
            Joinable::Cross { database, table } => {
                // <> [L]
                generate_cross_join(instructions, database, table);
                // <LxR> []
            }
            Joinable::Inner {
                database,
                table,
                on,
            } => {
                // <> [L]
                generate_inner_join(instructions, database, table, on);
                // <s(LxR)> []
            }
            Joinable::Left {
                database,
                table,
                on,
            } => {
                // <> [L]
                generate_left_join(instructions, database, table, on);
                // <u(s(LxR), c(LaR))> []
            }
            Joinable::Right {
                database,
                table,
                on,
            } => {
                // <> [L]
                generate_right_join(instructions, database, table, on);
                // <u(s(LxR), c(RaL))> []
            }
            Joinable::Outer {
                database,
                table,
                on,
            } => {
                // <> [L]
                generate_outer_join(instructions, database, table, on);
                // <u(u(s(LxR), c(LaR)),c(RaL))> []
            }
        }
    });

    if let Some(filter) = filter {
        instructions.push(Instruction::Select { expression: filter });
    }

    if let Some(columns) = columns {
        instructions.push(Instruction::Project { columns });
    }
}

fn generate_cross_join(
    instructions: &mut Vec<Instruction>,
    database: Option<String>,
    table: String,
) {
    // <> [L]
    instructions.push(Instruction::Read { database, table });
    // <R> [L]
    instructions.push(Instruction::Cross);
    // <LxR> []
}

fn generate_inner_join(
    instructions: &mut Vec<Instruction>,
    database: Option<String>,
    table: String,
    on: Expression,
) {
    // <> [L]
    generate_cross_join(instructions, database, table);
    // <LxR> []
    instructions.push(Instruction::Select { expression: on });
    // <s(LxR)> []
}

fn generate_anti_join(
    instructions: &mut Vec<Instruction>,
    database: Option<String>,
    table: String,
    expression: Expression,
) {
    // <> [L]
    instructions.push(Instruction::Read { database, table });
    // <R> [L]
    instructions.push(Instruction::Antijoin { expression });
    // <RaL> []
}

fn generate_inverse_anti_join(
    instructions: &mut Vec<Instruction>,
    database: Option<String>,
    table: String,
    expression: Expression,
) {
    instructions.push(Instruction::Read { database, table });
    // <R> [L]
    instructions.push(Instruction::Swap);
    // <L> [R]
    instructions.push(Instruction::Antijoin { expression });
    // <RaL> []
}

fn generate_left_join(
    instructions: &mut Vec<Instruction>,
    database: Option<String>,
    table: String,
    on: Expression,
) {
    // <> [L]
    generate_duplicate_stack_top(instructions);
    // <> [L, L]
    generate_anti_join(instructions, database.clone(), table.clone(), on.clone());
    // <LaR> [L]
    generate_swap_push(instructions);
    // <> [L, LaR]
    generate_inner_join(instructions, database, table, on);
    // <s(LxR)> [LaR]
    instructions.push(Instruction::Swap);
    // <LaR> [s(LxR)]
    generate_merge_iterators(instructions);
    // <u(s(LxR), c(LaR))> []
}

fn generate_right_join(
    instructions: &mut Vec<Instruction>,
    database: Option<String>,
    table: String,
    on: Expression,
) {
    // <> [L]
    generate_duplicate_stack_top(instructions);
    // <> [L, L]
    generate_inverse_anti_join(instructions, database.clone(), table.clone(), on.clone());
    // <RaL> [L]
    generate_swap_push(instructions);
    // <> [L, RaL]
    generate_inner_join(instructions, database, table, on);
    // <s(LxR)> [RaL]
    instructions.push(Instruction::Swap);
    // <RaL> [s(LxR)]
    generate_merge_iterators(instructions);
    // <u(s(LxR), c(RaL))> []
}

fn generate_outer_join(
    instructions: &mut Vec<Instruction>,
    database: Option<String>,
    table: String,
    on: Expression,
) {
    // <> [L]
    generate_duplicate_stack_top(instructions);
    // <> [L, L]
    generate_duplicate_stack_top(instructions);
    // <> [L, L, L]
    generate_inner_join(instructions, database.clone(), table.clone(), on.clone());
    // <s(LxR)> [L, L]
    generate_swap_push(instructions);
    // <> [L, s(LxR), L]
    generate_anti_join(instructions, database.clone(), table.clone(), on.clone());
    // <LaR> [s(LxR), L]
    generate_merge_iterators(instructions);
    // <u(s(LxR), c(LaR))> [L]
    generate_swap_push(instructions);
    // <> [L, u(s(LxR), c(LaR))]
    generate_inverse_anti_join(instructions, database, table, on);
    // <RaL> [u(s(LxR), c(LaR))]
    generate_merge_iterators(instructions);
    // <u(u(s(LxR), c(LaR)),c(RaL))> []
}

fn generate_duplicate_stack_top(instructions: &mut Vec<Instruction>) {
    // <> [L]
    instructions.push(Instruction::Clone);
    // <L> [L]
    instructions.push(Instruction::Push);
    // <> [L, L]
}

fn generate_swap_push(instructions: &mut Vec<Instruction>) {
    // <A> [B]
    instructions.push(Instruction::Swap);
    // <B> [A]
    instructions.push(Instruction::Push);
    // <> [B, A]
}

fn generate_merge_iterators(instructions: &mut Vec<Instruction>) {
    // <A> [B]
    instructions.push(Instruction::CopyColumns);
    // <c(A)> [B]
    instructions.push(Instruction::Union);
    // <u(B,c(A))> []
}
