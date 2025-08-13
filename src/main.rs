#[derive(Clone, Copy)]
enum ValueType {
    Any,
    Int,
    String,
}

// so packing this whole thing to 64 bits somehow would be good. i only need 48 bits of value etc. And pointers etc.
#[derive(Clone, Copy)]
pub struct Value {
    ty: ValueType,
    value: i64
}

#[derive(Clone)]
enum Instruction {
    LoadInt(i64),
    LoadString(&'static str),
    Dup,
    Swap,
    Len,
    Discard, // how many to pop (false is 0)
    Max,
    Min,
    Greater,
    Less,
    Equal,
    NotEqual,

    Add,
    Sub,
    Mul,
    Div,

    Print,
}

impl Instruction {
    pub fn execute(&self, interpreter: &mut Interpreter) -> Result<(), String> {
        match self {
            Self::Dup => {
                let last = interpreter.stack.last().ok_or("Dup on empty stack")?;
                interpreter.stack.push(last.clone());
                Ok(())
            },
            Self::Swap => {
                let last = *interpreter.stack.last().ok_or("Swap on empty stack")?;
                let second_last = *interpreter.stack.get(interpreter.stack.len() - 2).ok_or("Swap on stack with less than 2 items")?;
                let len = interpreter.stack.len();
                interpreter.stack[len - 1] = second_last;
                interpreter.stack[len - 2] = last;
                Ok(())
            },
            Self::Len => {
                let last = interpreter.stack.pop().ok_or("Len on empty stack")?;
                let len = interpreter.string_heap[last.value as usize].len();
                interpreter.stack.push(Value { ty: ValueType::Int, value: len as i64 });
                Ok(())
            },
            Self::Discard => {
                let last = interpreter.stack.pop().ok_or("Discard on empty stack")?;
                let discard_count = last.value.try_into().map_err(|_| "Discard count must be an integer")?;
                for _ in 0..discard_count {
                    interpreter.stack.pop().ok_or("Pop too much in Discard")?;
                }
                Ok(())
            },
            Self::Max => {
                let last = interpreter.stack.pop().ok_or("Max on empty stack")?;
                let second_last = interpreter.stack.pop().ok_or("Max on stack with less than 2 items")?;
                interpreter.stack.push(Value { ty: ValueType::Int, value: last.value.max(second_last.value) });
                Ok(())
            },
            Self::Min => {
                let last = interpreter.stack.pop().ok_or("Min on empty stack")?;
                let second_last = interpreter.stack.pop().ok_or("Min on stack with less than 2 items")?;
                interpreter.stack.push(Value { ty: ValueType::Int, value: last.value.min(second_last.value) });
                Ok(())
            },
            Self::Greater => {
                let last = interpreter.stack.pop().ok_or("Greater on empty stack")?;
                let second_last = interpreter.stack.pop().ok_or("Greater on stack with less than 2 items")?;
                interpreter.stack.push(Value { ty: ValueType::Int, value: (last.value > second_last.value) as i64 });
                Ok(())
            },
            Self::Less => {
                let last = interpreter.stack.pop().ok_or("Less on empty stack")?;
                let second_last = interpreter.stack.pop().ok_or("Less on stack with less than 2 items")?;
                interpreter.stack.push(Value { ty: ValueType::Int, value: (last.value < second_last.value) as i64 });
                Ok(())
            },
            Self::Equal => {
                let last = interpreter.stack.pop().ok_or("Equal on empty stack")?;
                let second_last = interpreter.stack.pop().ok_or("Equal on stack with less than 2 items")?;
                interpreter.stack.push(Value { ty: ValueType::Int, value: (last.value == second_last.value) as i64 });
                Ok(())
            },
            Self::NotEqual => {
                let last = interpreter.stack.pop().ok_or("NotEqual on empty stack")?;
                let second_last = interpreter.stack.pop().ok_or("NotEqual on stack with less than 2 items")?;
                interpreter.stack.push(Value { ty: ValueType::Int, value: (last.value != second_last.value) as i64 });
                Ok(())
            },
            Self::Add => {
                let last = interpreter.stack.pop().ok_or("Add on empty stack")?;
                let second_last = interpreter.stack.pop().ok_or("Add on stack with less than 2 items")?;
                interpreter.stack.push(Value { ty: ValueType::Int, value: last.value + second_last.value });
                Ok(())
            },
            Self::Sub => {
                let last = interpreter.stack.pop().ok_or("Sub on empty stack")?;
                let second_last = interpreter.stack.pop().ok_or("Sub on stack with less than 2 items")?;
                interpreter.stack.push(Value { ty: ValueType::Int, value: last.value - second_last.value });
                Ok(())
            },
            Self::Mul => {
                let last = interpreter.stack.pop().ok_or("Mul on empty stack")?;
                let second_last = interpreter.stack.pop().ok_or("Mul on stack with less than 2 items")?;
                interpreter.stack.push(Value { ty: ValueType::Int, value: last.value * second_last.value });
                Ok(())
            },
            Self::Div => {
                let last = interpreter.stack.pop().ok_or("Div on empty stack")?;
                let second_last = interpreter.stack.pop().ok_or("Div on stack with less than 2 items")?;
                interpreter.stack.push(Value { ty: ValueType::Int, value: last.value / second_last.value });
                Ok(())
            },
            Self::Print => {
                let last = interpreter.stack.pop().ok_or("Print on empty stack")?;
                match last.ty {
                    ValueType::Int => println!("{}", last.value),
                    ValueType::String => println!("{}", interpreter.string_heap[last.value as usize]),
                    _ => return Err("Print on non-string or non-int stack".to_string()),
                }
                Ok(())
            },
            Self::LoadInt(value) => {
                interpreter.stack.push(Value { ty: ValueType::Int, value: *value });
                Ok(())
            },
            Self::LoadString(value) => {
                interpreter.stack.push(Value { ty: ValueType::String, value: interpreter.string_heap.len() as i64 });
                interpreter.string_heap.push(value.to_string());
                Ok(())
            },
        }
    }
}

pub struct Interpreter {
    string_heap: Vec<String>,
    stack: Vec<Value>,
}

pub struct Program {
    instructions: Vec<Instruction>,
}

impl Interpreter {
    pub fn new() -> Self {
        Self { string_heap: Vec::new(), stack: Vec::new() }
    }

    pub fn run(&mut self, program: &Program) -> Result<(), String> {
        for instruction in program.instructions.iter() {
            instruction.execute(self)?;
        }
        Ok(())
    }
}

fn main() -> Result<(), String> {
    let mut interpreter = Interpreter::new();
    let program = Program { instructions: vec![
        Instruction::LoadInt(69),
        Instruction::LoadInt(2),
        Instruction::Mul,
        Instruction::Print,
        Instruction::LoadString("ASDFASDF"),
        Instruction::Print,
    ] };
    interpreter.run(&program)?;
    Ok(())
}

// this is almost a production ready interpreter lmfao
// it only needs more output ones like print to add gold, etc.
// also needs to handle types and 

// and the hookin system.
// e.g. 
// :START_ROUND
// :DAMAGE
// etc.

// some shit can also be state based
// count relics of type

// so look it wont exactly make it faster but it can try not to make it much slower.

// state based shit though like, enables gnomes to stand on ice? or. buildable(p). etc
// pointlist etc. lol

// wait the Discard N idea kind of mixed the concept of the instruction tape and the stack together. but maybe they are in a weird way.


// so rn it cant but it could


// literally on the other side I have like an array of programs that i can call, to get a numerical value or to do a bunch of side effects, etc.
// i probably want a sparse definition because MxN is large.

// nb probably want some kind of fuzzer just to make sure there are no errors, impl mock run for instruction

// quotes vs non quotes is interesting. i think with quotes it would be like 1 level crazier where they could make literally anything but then  it would be 


// todo term combining but not quote

// oh shit music notation has similar syntax. Coda is like jump. side effects are more straightforward like play this note or that note. Pause etc.
// music could run it for sample callback lol.