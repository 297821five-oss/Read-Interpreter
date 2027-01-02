# Syntax

### **Comments**
In Read, there are only single line comments. To start a comment type '#'.
```
Print "Hello Read"
#This is a comment!
```
*Will Run*

```
Print "Hello Read"
This is Not a comment
```
*Will **NOT** Run*

### **Variables**

- **Make** is used to declare a new variable.
```
Make a = 0
Make b = 1
```

Variables can be accessed using the identifier(x). To modify a variable's stored value you use a reference(&) just before the identifier(&x).
For example:
```
Make x = 15

Print x

#Prints 15

Add 5 to &x

#Makes x = 20

#Or for Div/Mod

Make x = 14

Mod &x by 4

#Makes x = 2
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

The Read operators consist of the English-language instructions, rather than the regular symbols. Such as Add, Sub, Mul, Div, Mod(Modulo). To perform the operation you must use the *Word* for that operation, rather than using the symbol. Using an operator outside of a Print statement does NOT print it automatically. The main use of operators outside of Print is for variable mutation.

- **Add**
```
Add 5 to 5
```
- **Sub** Used to subtract two values/variables, ensure that you have the main number second as the operation is done with `(val2) - (val1)` since it is read that way.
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
- **Mod** Does integer division but returns the remainder rather than the quotient
```
Mod 14 by 4
```
*Note: Floating point numbers can NOT be in the same expression as an Integer.*
**eg.**
```
Add 1.0 to 4.0
```
*Works*
```
Add 1 to 4.0
```
*Does NOT Work*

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
*(Each statement is meant to have no closing bracket, for EndIf fulfills the missing bracket's purpose.)*

### While Loops
**While Loops** in *Read* are written the same way as *most* programming languages, but use the same singular *opening delimiter([)* and an *EndWhile*, similar to: **If, IfElse,** and **Else**. **While Loops** in *Read* can utilize the **Mode(:)** to access different **While Blocks**. The **While Blocks** are accessed via an Arrow(->) followed by the Blocks Index. The Block ID scheme follows the same as an Array does -> [0][1][2].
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

### **For Loops**

Just like **While Loops**, a **For Loop** works like in other languages. It iterates a block of code until the set condition is met. **For Loops** in *Read* use the same style of syntax as C/C++,
however instead of the normal ";", you will use an Arrow(->).
```
For Make i = 0 -> i < 5 -> Add 1 to &i [
    Print "This loops 5 times"
EndFor
```

### **Functions**

In Read, Functions are used by writing "Function", followed by the Function name + parenthesis for parameters. To call a **Function** you use the keyword "**Call**". After writing Call you write your functions name and parenthesis, that contain your arguments for the function.

```
Function add_numbers(a, b) [
    Print : Add a to b
EndFunc

Call add_numbers(5, 10)
```
*Note For UpdBlkID in functions. If you have a function meant to update a while loops Block ID, Dont. Functions can not touch an out of scope While loops Block ID.*
