<!-- help-ids: strand.grow, Grow Strands ; template: tool ; since: 0.1.2 -->
# Grow Strands

Grow Strands is a Mesh Stack operation that grows strands out of a surface: hair on a head, fur on an animal, grass on the ground, wires out of a panel. Each strand is a polyline, so a [cloth](../animation/cloth.md) with **Strands** on can simulate it as hair.

## How to use

1. Select the mesh to grow from and choose Add Operator > Curves > **Grow Strands** in the Mesh Stack.
2. Set **Strands**, **Length** and **Segments**. To grow from only part of the mesh, pick its polygons with the operation's **Selection**.
3. To simulate the strands, turn **Keep Surface** off (so only the strands are left), freeze the stack, make the mesh a cloth and turn **Strands** on. Attach the roots to the head's rigid body (the **Strand Roots** weight map holds them), or turn **Pin Roots** on so they ride on the item.

The same **Seed** always grows the same strands.

## Properties

| Name | What it does | Default |
|---|---|---|
| **Strands** | How many strands grow, spread over the surface by area. | 200 |
| **Length** | How long each strand is. | 100 mm |
| **Length Random** | Up to this share shorter, at random. | 20% |
| **Segments** | Segments per strand. More bend more smoothly and cost more to simulate. | 12 |
| **Lean** | How far each strand turns from the surface's normal towards −Y by its tip. | 0% |
| **Curl Radius** | Strands wind round their line by this radius. 0 is straight. | 0 mm |
| **Curl Turns** | How many times a strand winds round over its length. | 3 |
| **Seed** | Another seed gives other roots and lengths. | 1 |
| **Keep Surface** | Keeps the polygons the strands grow from. | On |
| **Pin Roots** | Weights each root and the point after it in the **Pin** map, so a cloth's roots ride on the item and keep their direction. | Off |

## Weight maps

- **Strand Roots**: 1 on the first point of every strand. Attach these points to a body.
- **Strand Along**: 0 at each root to 1 at its tip.

## Related

- [Cloth](../animation/cloth.md): Strands, for simulating hair.
