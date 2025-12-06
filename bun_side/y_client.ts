import * as fs from "fs";
import * as Y from "yjs";

// 1. Load initial state written by Rust
const rustState = fs.readFileSync("../state_from_rust.bin");
console.log("Bun: read", rustState.length, "bytes from ../state_from_rust.bin");

// 2. Construct a Y.Doc and apply Rust's update
const doc = new Y.Doc();
Y.applyUpdate(doc, new Uint8Array(rustState));

const text = doc.getText("editor");
console.log("Bun: initial text from Rust =", JSON.stringify(text.toString()));

// 3. Modify the text from JS side
const current = text.toString();
text.insert(current.length, " + Bun/Yjs says hi");

// 4. Encode full state again and write it out
const outUpdate = Y.encodeStateAsUpdate(doc);
fs.writeFileSync("../state_from_bun.bin", Buffer.from(outUpdate));

console.log(
  "Bun: final text =",
  JSON.stringify(text.toString()),
  "written to ../state_from_bun.bin"
);

