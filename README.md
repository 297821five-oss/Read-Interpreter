<div align="center">
  This Interpreter is in its "toy" phase.
</div>

# What is Read?
Read is a new dynamically typed language written entirely in Rust. It is read as you would in English and follows top down instruction order similar to ASM. It is in early development and will be used in future projects that I will not name currently. but in the future I would like it to be a fully fledged language.

# Quick Start

Clone the Git repository by running:
```
git clone https://github.com/297821five-oss/Read-Interpreter && cd Read-Interpreter
```

To run the Example.read file, you can use:
```
cargo run --quiet -- src/Example.read
```
The  `--quiet` flag is optional to suppress logs made by rustc.

# Syntax

### **Variables**

- **Make** is used to declare a new variable.
```
Make a = 0
Make b = 1
```

Variables can be accessed using the identifier(x). To modify a variable's stored value you use a reference(&) just before the identifier(&x).
For example:
```
Make x = 2
Print x
Add 5 to &x
```
*Note: Sub semantics make references on the **Left** side of **From** designate it as the mutation target.*


**e.g.**
```
Make x = 15
Make y = 10
Sub &x from y
```
*Outputs: 5*
*Reason: This equates to x = x - y, meaning 15 - 10 = 5*

### **Operators**

The Read operators consist of the English-language instructions, rather than the regular symbols. Such as Add, Sub, Mul, Div. To perform the operation you must use the english word for that operation because you're not using the symbol. Using an operator outside of a Print statement does NOT print it automatically. The main use of operators outside of Print is for variable mutation or for whatever use you'd like. 

- **Add**
```
Add 5 to 5
```
- **Sub** used to subtract two values/variables, ensure that you have the main number second as the operation is done with `(val2) - (val1)` since it is read that way.
```
Sub 5 from 10
```
- **Mul**
```
Mul 5 by 2
```
- **Div**
```
Div 10 by 2
```
### **Print**

Print outputs the argument given to it:
```
Print "Hello, World!"
```

However to print numeric operations you use a **mode**.

A **mode** is used via `:`.
```
Print : Add 4 to 4
```
Output:
```
8
```


### **If IfElse Else**
**If**, **IfElse**, and **Else** in Read are used just like every other language,
however the **Else** block is a required block that goes with the main If.
The **Else** does not use an opening bracket but instead uses an Arrow(->) to mark the start of the **Else**
Currently, **If**, **IfElse** comparisons can *Not* be used for comparing **Strings**, **Char**, or **Boolean** datatypes.

```
If x == 4 [
     Print "x = 4"
Else ->
     Print "x =/= 4"
EndIf
```
*Will run*
```
If x == 4 [
     Print "x = 4"
IfElse x == 5 [
     Print "x = 5"
Else ->
     Print "x is neither 4 nor 5"
EndIf
```
*Will run*
```
If x == true [
      Print "True"
Else ->
      Print "False"
EndIf
```
*Will **NOT** run*
(Each statement is meant to have no closing bracket, for EndIf fulfills the missing brackets purpose.)

### While Loops
**While Loops** in *Read* are written the same way as *Most* programming languages, but use the same singular *opening delimiter([)* and an *EndWhile* as the **If, IfElse,** and **Else**. **While Loops** in *Read* can utilize the **Mode(:)** to access different **While Blocks**. The **While Blocks** are accessed via an Arrow(->) followed by the Blocks Index. The Block ID scheme follows the same as an Array does -> [0][1][2].
```
Make x = 0

While x < 10 [
        Print x
        Add 1 to &x
EndWhile
```
```
Make x = 0

While x < 10 : -> 1 [
        Print x
        Add 1 to &x
EndBlock
        Print "This Won't Iterate X"
EndBlock
EndWhile
```
To access a different **While Block** after setting the main **Block ID**, you can use the ControlFlow statement **UpdBlkID**. To do this set **UpdBlkID = (New While Block)**
```
Make x = 0

While x < 10 : -> 1 [
        Print "This is Block 0"
        Make x = 10
EndBlock
        Print "This is Block 1"
        UpdBlkID = 0
EndBlock
EndWhile
```
You can nest an **If/Else** inside of a **While Loop** and stil update the **Block ID**.
```
Make x = 0
Make y = 10

While x < y : -> 1 [
	Print "This is Block 0"
	Make x = 10
EndBlock
	If x == 0 [
		UpdBlkID = 0
	Else ->
	EndIf
EndBlock
EndWhile
```

### **Comments**
Currently there is no implemented **comments** yet. Trying to write a comment will cause the interpreter to panic and fail to execute your code. *Comments will be added in the future.*

### **Credits**
Big Thank You to:<br>
GitHubUsername: [SHK-Shakle](https://github.com/SHK-Shakle)<br>
Profile: https://github.com/SHK-Shakle


(Reformatted Everything above If, IfElse, and Else for me because I had no idea how to format .md)