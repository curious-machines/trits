# Balanced Ternary Processor - ISA Reference

## Overview

A RISC-style processor operating on **27-trit balanced ternary words**. Each trit has three values: **N** (-1), **Z** (0), and **P** (+1). A 27-trit word can represent integers in the range **-3,812,798,742,493** to **+3,812,798,742,493**.

Key properties:
- **Word size**: 27 trits (encoded as 54 bits internally)
- **Registers**: 27 general-purpose registers (R0-R26)
- **Memory**: Word-addressable, with configurable size
- **Endianness**: Not applicable (word-addressable)
- **Instruction encoding**: Fixed 27-trit words

## Registers

| Register | Alias | Description |
|----------|-------|-------------|
| R0 | ZERO | Hardwired to zero (writes are ignored) |
| R1 | RA | Return address |
| R2 | SP | Stack pointer |
| R3 | FP | Frame pointer |
| R4-R7 | - | Argument / return value registers |
| R8-R12 | - | Caller-saved temporaries |
| R13-R25 | - | Callee-saved / general purpose |
| R26 | GP | Global pointer |

Register indices are encoded in 3 balanced ternary trits, giving the range 0-26 (stored as balanced value -13 to +13, mapped by adding 13).

### Special CPU State

| Name | Width | Description |
|------|-------|-------------|
| PC | 27 trits | Program counter |
| Condition | 1 trit | Comparison result: N (less), Z (equal), P (greater) |
| Overflow | 1 trit | Set to P on arithmetic overflow |
| FP Exception | 1 trit | Set to P on floating-point exception (NaN/Inf result) |

## Instruction Formats

All instructions are encoded in a single 27-trit word. The top 5 trits (22-26) form the opcode.

### Opcode Layout

The opcode is split into a **category** (2 trits, positions 25-26) and a **sub-opcode** (3 trits, positions 22-24).

| Category (t26, t25) | Name | Format |
|---------------------|------|--------|
| NN | Integer ALU | R-type |
| NZ | Ternary Logic | R-type |
| NP | Shifts | R-type |
| ZN | Loads | I-type |
| ZZ | Stores | S-type |
| ZP | Branches | I-type |
| PN | Jumps | J-type / I-type |
| PZ | Immediates | I-type |
| PP | FP + System | R-type |

### R-type (Register-Register)

```
[5 opcode][3 rd][3 rs1][3 rs2][5 func][8 reserved]
 t26-t22   t21-t19 t18-t16 t15-t13 t12-t8  t7-t0
```

Used by: Integer ALU, Ternary Logic, Shifts, Floating Point, System.

### I-type (Immediate)

```
[5 opcode][3 rd][3 rs1][16 imm]
 t26-t22   t21-t19 t18-t16 t15-t0
```

16-trit immediate range: -21,523,360 to +21,523,360.

Used by: Loads, Branches, JALR, Immediates (LOADI, LUI, AUIPC, ADDI, CMPI).

### S-type (Store)

```
[5 opcode][3 imm_hi][3 rs1][3 rs2][13 imm_lo]
 t26-t22   t21-t19   t18-t16 t15-t13 t12-t0
```

The immediate is split: `imm = imm_hi * 3^13 + imm_lo`.

Used by: Store instructions.

### J-type (Jump)

```
[5 opcode][3 rd][19 imm]
 t26-t22   t21-t19 t18-t0
```

19-trit immediate range: -581,130,733 to +581,130,733.

Used by: JUMP, JAL.

## Instruction Reference

### Integer ALU (Category NN, R-type)

| Mnemonic | Func | Operands | Description |
|----------|------|----------|-------------|
| ADD | 0 | rd, rs1, rs2 | rd = rs1 + rs2 (sets overflow flag) |
| SUB | 1 | rd, rs1, rs2 | rd = rs1 - rs2 (sets overflow flag) |
| MUL | 2 | rd, rs1, rs2 | rd = rs1 * rs2 (low word, sets overflow flag) |
| DIV | 3 | rd, rs1, rs2 | rd = rs1 / rs2 (truncated toward zero; traps on divide by zero) |
| MOD | 4 | rd, rs1, rs2 | rd = rs1 % rs2 (remainder; traps on divide by zero) |
| NEG | 5 | rd, rs1 | rd = -rs1 (arithmetic negation) |
| CMP | 6 | rs1, rs2 | Set condition flag: N if rs1 < rs2, Z if equal, P if rs1 > rs2 |

### Ternary Logic (Category NZ, R-type)

All ternary logic operations work **per-trit** across the entire 27-trit word.

| Mnemonic | Func | Operands | Description |
|----------|------|----------|-------------|
| TMIN | 0 | rd, rs1, rs2 | Tritwise min (ternary AND) |
| TMAX | 1 | rd, rs1, rs2 | Tritwise max (ternary OR) |
| TCONS | 2 | rd, rs1, rs2 | Tritwise consensus: if a == b then a, else Z |
| TANY | 3 | rd, rs1, rs2 | Tritwise any: if a != b then first non-zero, else Z |
| TSUM | 4 | rd, rs1, rs2 | Per-trit sum mod 3 (no carry propagation) |
| TMUL | 5 | rd, rs1, rs2 | Per-trit multiply |
| TNOT | 6 | rd, rs1 | Tritwise NOT: N<->P, Z stays (same as NEG) |
| TSHIFT | 7 | rd, rs1 | Tritwise cycle: N->Z->P->N |
| TINV | 8 | rd, rs1 | Tritwise inverse cycle: P->Z->N->P |

### Shifts (Category NP, R-type)

Shift amount is taken from rs2 (as a non-negative integer). Shifts operate on trit positions.

| Mnemonic | Func | Operands | Description |
|----------|------|----------|-------------|
| SHL | 0 | rd, rs1, rs2 | Shift left by rs2 trit positions (fill with Z) |
| SHR | 1 | rd, rs1, rs2 | Arithmetic shift right (replicate sign trit) |
| SHRL | 2 | rd, rs1, rs2 | Logical shift right (fill with Z) |
| ROTL | 3 | rd, rs1, rs2 | Rotate left by rs2 trit positions |
| ROTR | 4 | rd, rs1, rs2 | Rotate right by rs2 trit positions |

### Loads (Category ZN, I-type)

Syntax: `LOAD rd, rs1, imm` -- `rd = mem[rs1 + imm]`

| Mnemonic | Sub-opcode | Operands | Description |
|----------|-----------|----------|-------------|
| LOAD | 0 | rd, rs1, imm | Load full word from memory |
| LOADH | 1 | rd, rs1, imm | Load half-word (14 trits), sign-extend to 27 |
| LOADB | -1 | rd, rs1, imm | Load tryte (3 trits), sign-extend to 27 |

### Stores (Category ZZ, S-type)

Syntax: `STORE rs1, rs2, imm` -- `mem[rs1 + imm] = rs2`

| Mnemonic | Sub-opcode | Operands | Description |
|----------|-----------|----------|-------------|
| STORE | 0 | rs1, rs2, imm | Store full word to memory |
| STOREH | 1 | rs1, rs2, imm | Store half-word (lower 14 trits of rs2) |
| STOREB | -1 | rs1, rs2, imm | Store tryte (lower 3 trits of rs2) |

### Branches (Category ZP, I-type)

All branches are **PC-relative**: if the condition is true, `PC = PC + imm`; otherwise `PC = PC + 1`. The condition is tested against the **condition flag** set by a prior CMP/CMPI/FCMP instruction. The rs1 operand is encoded but ignored by execution (typically R0).

Syntax: `Bxx R0, label` (assembler computes the offset automatically)

| Mnemonic | Sub-opcode | Condition | Description |
|----------|-----------|-----------|-------------|
| BEQ | 0 | condition == Z | Branch if equal |
| BNE | 1 | condition != Z | Branch if not equal |
| BLT | -1 | condition == N | Branch if less than |
| BGT | 2 | condition == P | Branch if greater than |
| BLE | -2 | condition != P | Branch if less or equal |
| BGE | 3 | condition != N | Branch if greater or equal |

### Jumps (Category PN)

| Mnemonic | Sub-opcode | Format | Operands | Description |
|----------|-----------|--------|----------|-------------|
| JUMP | 0 | J-type | imm | PC = PC + imm (unconditional jump) |
| JAL | 1 | J-type | rd, imm | rd = PC + 1; PC = PC + imm (jump and link) |
| JALR | -1 | I-type | rd, rs1, imm | rd = PC + 1; PC = rs1 + imm (jump and link register) |

### Immediates (Category PZ, I-type)

| Mnemonic | Sub-opcode | Operands | Description |
|----------|-----------|----------|-------------|
| LOADI | 0 | rd, imm | rd = sign-extend(imm) (16-trit immediate) |
| LUI | 1 | rd, imm | rd = imm << 11 (load upper immediate) |
| AUIPC | -1 | rd, imm | rd = PC + (imm << 11) (add upper immediate to PC) |
| ADDI | 2 | rd, rs1, imm | rd = rs1 + imm (add immediate) |
| CMPI | -2 | rs1, imm | Set condition flag: compare rs1 with immediate |

### Floating Point (Category PP, R-type)

All floating-point instructions use the balanced ternary floating-point format (see below). They set the FP exception flag if the result is NaN or infinity.

**Note**: The floating-point mnemonics (FADD, FSUB, etc.) are implemented in the processor and encoder but are not yet registered in the assembler's lexer. They will be treated as label references until added to the known mnemonic list. The instruction encoding and execution are fully functional.

| Mnemonic | Func | Operands | Description |
|----------|------|----------|-------------|
| FADD | 10 | rd, rs1, rs2 | rd = rs1 + rs2 (float add) |
| FSUB | 11 | rd, rs1, rs2 | rd = rs1 - rs2 (float subtract) |
| FMUL | 12 | rd, rs1, rs2 | rd = rs1 * rs2 (float multiply) |
| FDIV | 13 | rd, rs1, rs2 | rd = rs1 / rs2 (float divide) |
| FSQRT | 14 | rd, rs1 | rd = sqrt(rs1) (square root) |
| FNEG | 15 | rd, rs1 | rd = -rs1 (float negate) |
| FCMP | 16 | rs1, rs2 | Set condition flag: float compare |
| FCVTIF | 17 | rd, rs1 | rd = float(rs1) (integer to float) |
| FCVTFI | 18 | rd, rs1 | rd = int(rs1) (float to integer, truncate toward zero) |

### System (Category PP, R-type)

| Mnemonic | Func | Operands | Description |
|----------|------|----------|-------------|
| NOP | 0 | (none) | No operation |
| HALT | 1 | (none) | Halt the processor |
| IOREAD | 2 | rd, rs1 | rd = IO port read from port address rs1 |
| IOWRITE | 3 | rs1, rs2 | Write rs2 to IO port address rs1 |

## Pseudo-Instructions

The assembler supports the following pseudo-instructions that expand into one or more real instructions:

| Pseudo | Expansion | Description |
|--------|-----------|-------------|
| `LI rd, imm` | `LOADI rd, imm` (if fits in 16 trits) or `LUI rd, upper` + `ADDI rd, rd, lower` | Load arbitrary immediate |
| `MOV rd, rs` | `ADD rd, rs, R0` | Copy register |
| `RET` | `JALR R0, R1, 0` | Return from subroutine |
| `CALL label` | `JAL R1, label` | Call subroutine (PC-relative) |

## Ternary Logic Truth Tables

The 9 ternary operations, applied per-trit:

### Unary Operations

**TNOT** (negation):

| Input | Output |
|-------|--------|
| N | P |
| Z | Z |
| P | N |

**TSHIFT** (cycle N->Z->P->N):

| Input | Output |
|-------|--------|
| N | Z |
| Z | P |
| P | N |

**TINV** (inverse cycle P->Z->N->P):

| Input | Output |
|-------|--------|
| N | P |
| Z | N |
| P | Z |

Note: TSHIFT and TINV are inverses of each other. Applying either three times yields the identity.

### Binary Operations

**TMIN** (ternary AND / minimum):

| A \ B | N | Z | P |
|-------|---|---|---|
| **N** | N | N | N |
| **Z** | N | Z | Z |
| **P** | N | Z | P |

**TMAX** (ternary OR / maximum):

| A \ B | N | Z | P |
|-------|---|---|---|
| **N** | N | Z | P |
| **Z** | Z | Z | P |
| **P** | P | P | P |

**TCONS** (consensus: agree or zero):

| A \ B | N | Z | P |
|-------|---|---|---|
| **N** | N | Z | Z |
| **Z** | Z | Z | Z |
| **P** | Z | Z | P |

**TANY** (any: first non-zero if different, Z if same):

| A \ B | N | Z | P |
|-------|---|---|---|
| **N** | Z | N | N |
| **Z** | N | Z | P |
| **P** | P | P | Z |

**TSUM** (tritwise addition mod 3):

| A \ B | N | Z | P |
|-------|---|---|---|
| **N** | P | N | Z |
| **Z** | N | Z | P |
| **P** | Z | P | N |

**TMUL** (tritwise multiplication):

| A \ B | N | Z | P |
|-------|---|---|---|
| **N** | P | Z | N |
| **Z** | Z | Z | Z |
| **P** | N | Z | P |

## Floating-Point Format

The processor uses a balanced ternary floating-point format packed into a single 27-trit word.

### Layout

```
[6 exponent (trits 21-26)][21 mantissa (trits 0-20)]
```

- **Exponent**: 6 trits, range -364 to +364
- **Mantissa**: 21 trits, range -5,230,176,601 to +5,230,176,601
- **Value** = mantissa * 3^exponent

### Normalization

Normal numbers have the most significant trit of the mantissa (trit 20) set to P or N. This maximizes precision.

### Special Values

| Value | Exponent | Mantissa |
|-------|----------|----------|
| Zero | 0 (all Z) | 0 (all Z) |
| +Infinity | 364 (all P) | +max (all P) |
| -Infinity | 364 (all P) | -max (all N) |
| NaN | 364 (all P) | anything else |

### Precision

With 21 mantissa trits, the format provides approximately 10 decimal digits of precision (since 3^21 ~ 10^10).

## Memory Map

The processor uses a flat, word-addressable memory space.

| Address Range | Description |
|--------------|-------------|
| 0 - 9999 | Program code and general data |
| 10000+ | Framebuffer (configurable via MMIO) |
| 60000+ | Stack (grows downward by convention) |
| 65500-65503 | Display MMIO registers |

### Display MMIO Registers

| Address | Name | Description |
|---------|------|-------------|
| 65500 | FB_BASE | Framebuffer base address in memory |
| 65501 | FB_WIDTH | Display width in pixels |
| 65502 | FB_HEIGHT | Display height in pixels |
| 65503 | FB_ENABLE | Display enable (>0 = enabled) |

### Pixel Format

Each pixel is one 27-trit word with the following channel layout:

```
[6 R (trits 21-26)][6 G (trits 15-20)][6 B (trits 9-14)][6 A (trits 3-8)][3 unused (trits 0-2)]
```

Each 6-trit channel has range -364 to +364, mapped linearly to 0-255:
- Channel value -364 -> 0 (minimum)
- Channel value 0 -> 127 (middle)
- Channel value +364 -> 255 (maximum)

A zero word (all Z trits) produces mid-gray with 50% alpha: RGBA(127, 127, 127, 127).
The all-P word produces white at full alpha: RGBA(255, 255, 255, 255).
The all-N word produces black at zero alpha: RGBA(0, 0, 0, 0).

## Condition System

Comparison instructions (CMP, CMPI, FCMP) set the processor's **condition flag** to a single trit:

| Condition | Trit Value | Meaning |
|-----------|-----------|---------|
| Less than | N | rs1 < rs2 |
| Equal | Z | rs1 == rs2 |
| Greater than | P | rs1 > rs2 |

Branch instructions test this flag:

| Branch | Test |
|--------|------|
| BEQ | condition == Z |
| BNE | condition != Z |
| BLT | condition == N |
| BGT | condition == P |
| BLE | condition != P (i.e., N or Z) |
| BGE | condition != N (i.e., Z or P) |

The condition flag naturally maps to balanced ternary: the comparison result is itself a trit (-1, 0, +1), which is the native representation.

## Assembly Syntax

### General Format

```
label:  MNEMONIC  operand1, operand2, operand3  ; comment
```

- Mnemonics and register names are **case-insensitive**
- Labels end with a colon and must be unique
- Comments begin with a semicolon (`;`)
- Whitespace is flexible (spaces or tabs)

### Register Names

Registers can be referred to by number or alias:

```
R0, R1, R2, ..., R26
ZERO, RA, SP, FP, GP
```

### Number Formats

| Format | Prefix | Example | Value |
|--------|--------|---------|-------|
| Decimal | (none) | `42`, `-7` | 42, -7 |
| Ternary | `0t` | `0tPNZ` | 6 |
| Hexadecimal | `0x` | `0xFF` | 255 |

Ternary literals use the characters **P** (+1), **Z** (0), and **N** (-1), with the leftmost character being the most significant trit.

### Directives

| Directive | Description |
|-----------|-------------|
| `.text` | Switch to text (code) section |
| `.data` | Switch to data section |
| `.org addr` | Set the assembly address to `addr` |
| `.word val` | Emit a single word with value `val` |
| `.ascii "str"` | Emit one word per character (ASCII values) |

### Calling Convention

The recommended calling convention:

1. Caller places arguments in R4-R7
2. Caller uses `CALL label` (saves return address in R1/RA)
3. Callee saves R1 and any callee-saved registers to the stack
4. Callee places return value in R4
5. Callee restores saved registers and uses `RET`

Stack operations:

```asm
; Push (allocate and store)
ADDI SP, SP, -1       ; SP -= 1
STORE SP, R4, 0       ; mem[SP] = R4

; Pop (load and deallocate)
LOAD R4, SP, 0        ; R4 = mem[SP]
ADDI SP, SP, 1        ; SP += 1
```

### Example Program

```asm
; Compute 5 + 3 = 8
    LOADI R4, 5         ; load first operand
    LOADI R5, 3         ; load second operand
    ADD R6, R4, R5      ; R6 = R4 + R5 = 8
    HALT
```
