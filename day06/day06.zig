const std = @import("std");

const input = @embedFile("input.txt");
const example =
    \\7-8
    \\6-9,8
    \\1-4,6
    \\5-7,6,2
    \\9-2,4
    \\3-1
    \\8-3
;

const MAX_NODES: usize = 2048;

const Node = struct {
    /// known edges to other nodes (corners have 2 edges)
    /// pointers to nodes[0] are empty edges
    edges: [4]usize = .{ 0, 0, 0, 0 },

    pub fn add_edge(self: *Node, destination: usize) void {
        for (&self.edges) |*edge| {
            if (edge.* == 0) {
                edge.* = destination;
                return;
            }
        }
        // TODO: error
    }

    pub fn defined_edges(self: Node) usize {
        var sum: usize = 0;
        for (self.edges) |edge| {
            if (edge != 0) sum += 1;
        }
        return sum;
    }

    pub fn corner(self: Node) bool {
        return self.defined_edges() == 2;
    }
};

const Nodes = struct {
    /// nodes indexed by value, nodes[0] left blank
    /// nodes[idx].edges
    ///
    /// when adding an edge, update *both* nodes
    /// (e.g. 1->2 updates nodes[1] and nodes[2])
    nodes: [MAX_NODES]Node = [_]Node{.{}} ** MAX_NODES,

    pub fn process_line(self: *Nodes, line: []const u8) !void {
        const dash: usize = std.mem.findPosLinear(u8, line, 0, "-").?;
        var comma: ?usize = std.mem.findPosLinear(u8, line, dash, ",");

        const start: []const u8 = line[0..dash];
        const a = try std.fmt.parseInt(usize, start, 10);

        if (comma != null) {
            var end: []const u8 = line[dash + 1 .. comma.?];
            var b = try std.fmt.parseInt(usize, end, 10);

            while (comma != null) {
                const next: ?usize = std.mem.findPosLinear(u8, line, comma.?, ",");
                end = if (next != null) line[comma.? + 1 .. next.?] else line[comma.? + 1 ..];

                b = try std.fmt.parseInt(usize, end, 10);
                self.nodes[a].add_edge(b);
                self.nodes[b].add_edge(a);

                if (next != null) comma = next.?;
            }
        } else {
            const end: []const u8 = line[dash + 1 ..];
            const b = try std.fmt.parseInt(usize, end, 10);

            self.nodes[a].add_edge(b);
            self.nodes[b].add_edge(a);
        }
    }
};

pub fn main() !void {
    std.debug.print("howdy!");
}

test "parsing" {
    var nodes: Nodes = .{};
    try nodes.process_line("12-3");

    try std.testing.expectEqual(
        Node{ .edges = .{ 3, 0, 0, 0 } },
        nodes.nodes[12],
    );
}

test "example (part 1)" {
    try std.testing.expect(true);
}

test "example (part 2)" {
    try std.testing.expect(true);
}
