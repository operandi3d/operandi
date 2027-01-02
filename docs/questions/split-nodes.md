# Node graph: splitting a node

- **NGS-Q01 (open).** NG-14a says an item may have several nodes, but not how
  one is made. On a rig page, **Split Node** moves the outputs to a new node
  beside the old one and **Join Nodes** undoes that (`item_nodes.rs`,
  2027-01-02).
- **NGS-Q02 (open).** NG-14a speaks of mapped channels. A Mesh Stack step's
  mesh input and output are domain ports, which NG-15 says look and behave
  the same, so a step splits too: one node takes the mesh and all other
  inputs, one gives the mesh and the output values (`stack_split.rs`,
  2027-01-02). A selection or falloff row splits the same way. Two nodes at
  most; should an output be on several, as on the rig?
- **NGS-Q03 (open).** Delete takes a second or later node off every page,
  while Delete on the item's first node takes it off this page only (NG-200).
- **NGS-Q04 (open).** Should Arrange keep an item's nodes in one row, in
  order, when no wire joins them? It follows wires only, so a split chain
  becomes two rows.
- **NGS-Q05 (open).** Delete on a step's second node gives its ports back to
  the first, because a step can't lose its mesh output.
