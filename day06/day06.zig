const std = @import("std");

const aocInput = @embedFile("input.txt");
const aocExample =
    \\7-8
    \\6-9,8
    \\1-4,6
    \\5-7,6,2
    \\9-2,4
    \\3-1
    \\8-3
;

const AocError = error{
    TooManyEdges,
};

const Node = struct {
    pub const MAX_EDGES: usize = 4;

    /// known edges to other nodes (corners have 2 edges)
    /// pointers to nodes[0] are empty edges
    edges: [MAX_EDGES]usize = @splat(0),

    pub fn add_edge(self: *Node, destination: usize) AocError!void {
        for (&self.edges) |*edge| {
            if (edge.* == 0) {
                edge.* = destination;
                return;
            }
        }
        return AocError.TooManyEdges;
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
    pub const MAX_NODES: usize = 2048;

    /// nodes indexed by value, nodes[0] left blank
    /// nodes[idx].edges
    ///
    /// when adding an edge, update *both* nodes
    /// (e.g. 1-2 updates nodes[1] and nodes[2])
    nodes: [MAX_NODES]Node = [_]Node{.{}} ** MAX_NODES,

    pub fn parse(input: []const u8) !Nodes {
        var nodes: Nodes = .{};

        var lines = std.mem.splitAny(u8, input, "\n");
        while (lines.next()) |line| {
            const trimmed = std.mem.trim(u8, line, "\n");
            if (trimmed.len == 0) continue;
            try nodes.process_line(line);
        }

        return nodes;
    }

    pub fn process_line(self: *Nodes, line: []const u8) !void {
        const dash: usize = std.mem.findPosLinear(u8, line, 0, "-").?;
        var comma: ?usize = std.mem.findPosLinear(u8, line, dash, ",");

        // find initial edge before optional comma
        const start: []const u8 = line[0..dash];
        const a = try std.fmt.parseInt(usize, start, 10);

        var end: []const u8 = line[dash + 1 .. (comma orelse line.len)];
        var b = try std.fmt.parseInt(usize, end, 10);

        // add initial edges
        try self.nodes[a].add_edge(b);
        try self.nodes[b].add_edge(a);

        // add any remaining edges after comma
        if (comma != null) {
            while (comma != null) {
                const next: ?usize = std.mem.findPosLinear(u8, line, comma.? + 1, ",");

                end = if (next != null) line[comma.? + 1 .. next.?] else line[comma.? + 1 ..];

                b = try std.fmt.parseInt(usize, end, 10);
                try self.nodes[a].add_edge(b);
                try self.nodes[b].add_edge(a);

                comma = next;
            }
        }
    }

    pub fn find_corners(self: Nodes) ![4]usize {
        var corners: [4]usize = @splat(0);
        var found: usize = 0;

        for (self.nodes, 0..) |node, idx| {
            if (node.defined_edges() == 2) {
                corners[found] = idx;
                found += 1;
            }
        }
        return corners;
    }

    pub fn find_corner(self: Nodes) ?usize {
        for (self.nodes, 0..) |node, idx| {
            if (node.defined_edges() == 2) {
                return idx;
            }
        }
        return null;
    }
};

pub fn solvePartOne(input: []const u8) u64 {
    const nodes = try Nodes.parse(input);
    var corner: ?usize = nodes.find_corner();

    var seen: [Nodes.MAX_NODES]usize = @splat(0);
    var diagonal: [Nodes.MAX_NODES]usize = @splat(0);

    while (corner != null) {
        const a, const b, _, _ = nodes.nodes[corner.?].edges;
        std.debug.print("{any}, {any}", .{ a, b });
    }

    return undefined; // TODO
}

pub fn main() !void {
    const nodes = try Nodes.parse(aocInput);

    std.debug.print("{any}\n", .{nodes.nodes});
    std.debug.print("{any}\n", .{nodes.find_corners()});
}

test "parsing" {
    const nodes = try Nodes.parse(aocExample);

    try std.testing.expectEqual(
        Node{ .edges = .{ 8, 5, 0, 0 } },
        nodes.nodes[7],
    );
}

test "example (part 1)" {
    try std.testing.expect(true);
}

test "example (part 2)" {
    try std.testing.expect(true);
}
