Currently, [`regionmap.rs`](./src/regionmap.rs) uses (something I'm pretty sure is called) a [connected component labelling](https://en.wikipedia.org/wiki/Connected-component_labeling) algorithm in `region_map_from_reselboard(rb: &ReselBoard). Given a grid of Resels, the method returns a "RegionMap", which assigns and maps collections of Resels by their coordinates.

The code looks like this:

```rust
  for x in 0..width { for y in 0..height {
    if !visited[x][y] {
      let resel = rb.board[x][y];

      if resel == Resel::Empty {
        visited[x][y] = true;
        region_to_xys[0].push((x,y));
      } else {
        // New region! Set up our variables and explore
        region_idx += 1;
        region_to_xys.push(Vec::new());
        region_to_resel.push(resel);
  
        // Neighbors only holds unvisited Resels of the .same() color
        let mut neighbors: Vec<(usize, usize)> = vec![(x,y)];
        while !neighbors.is_empty() {
          // Record new pixel in our region
          let (x, y) = neighbors.pop().unwrap();
          xy_to_region[x][y] = region_idx;
          region_to_xys[region_idx].push((x,y));
          visited[x][y] = true;

          
          for (nx, ny) in rb.get_neighbors(x, y) {
            if rb.board[nx][ny].same(resel) && !visited[nx][ny] {
              // Only add unvisited neighbor coordinates of the same class
              neighbors.push((nx, ny));
              visited[nx][ny] = true;
              //println!("... ({},{}) sees ({},{})", x,y, nx, ny);

            } // If unvisited & same class, add to queue
          } // ... and check each surrounding neighbor.
        } // For each queued neighbor, record it... 
      } // Start recording a new region!
    } // if unvisited,
  }} // for each x, y,
  ```

  Here, `rb.get_neighbors(x,y)` returns the list of absolute coordinates. What we want to do is:
  - Remove the concept of "per-class" neighborhoods.
  - Replace the `for (nx, ny) in rb.get_neighbors(x, y) {` loop with a method `neighbors.push(get_neighbors(...))`.
    - The idea: Each resel class has a method to identify neighbors to add, given its neighborhood.
    - Most elements: Simple orthogonal adjacencies.
      - I.e. Add orthogonal resels of the same class, include diagonals.
      - This checks a 1x1 neighborhood.
    - Wires: That too, but also include skip-crossings.
      - I.e. Orthogonal, but also where any two wires cross orthogonally.
      - No more diagonal.
      - This will need a 5x5 neighborhood
    - Should this be one-neighbor-at-a-time, or add ALL neighbors?
      - This `is_neighbor(neighborhood: resel[][], nx, ny) -> bool`
      - OR this `get_neighbors(neighborhood: resel[][]) -> bool[][]` (same size as `neighborhood`
        - Or `vec!<(ux, uy)[]>`.


  TODOs:

- [ ] Sketch out existing architecture.
  - Yeah, UML diagrams, I know, but it makes this easier to conceptualize and change.
  - Finish the thing in `ARCHITECTURE.md`?
- [ ] Finalize the idea for the algorithm.
- [ ] Re-view unit tests for:
  - [ ] resel.rs
  - [ ] reselboard.rs
  - [ ] regionmap.rs
  - [ ] incidencemap.rs
  - [ ] resocircuit.rs
- [ ] For each reviewed unit test,
  - [ ] Create new image cases to replace existing
  - [ ] Remove existing image cases, comment out existing code
  - [ ] Create new test case code, remove old comments
- [ ] Implement and iterate.
- [ ] Update README and ARCHITECTURE