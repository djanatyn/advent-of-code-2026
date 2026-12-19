const std = @import("std");

const aocInput = @embedFile("input.txt");

/// 4--9--2
/// |  |  |
/// 1--6--5
/// |  |  |
/// 3--8--7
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
    NotEnoughCorners,
};

const Node = struct {
    pub const MAX_EDGES: usize = 4;

    id: usize,
    edges: [MAX_EDGES]usize = @splat(0),

    pub fn addEdge(self: *Node, destination: usize) AocError!void {
        for (&self.edges) |*edge| {
            if (edge.* == 0) {
                edge.* = destination;
                return;
            }
        }
        return AocError.TooManyEdges;
    }

    pub fn definedEdges(self: Node) usize {
        var sum: usize = 0;
        for (self.edges) |edge| {
            if (edge != 0) sum += 1;
        }
        return sum;
    }

    pub fn corner(self: Node) bool {
        return self.definedEdges() == 2;
    }
};

const Nodes = struct {
    nodes: std.AutoHashMap(usize, Node),

    pub fn parse(alloc: std.mem.Allocator, input: []const u8) !Nodes {
        var nodes = Nodes{ .nodes = .init(alloc) };
        errdefer nodes.deinit();

        var lines = std.mem.splitAny(u8, input, "\n");
        while (lines.next()) |line| {
            if (std.mem.trim(u8, line, "\n").len == 0) continue;
            try nodes.processLine(line);
        }

        return nodes;
    }

    pub fn deinit(self: *Nodes) void {
        self.nodes.deinit();
    }

    pub fn addEdge(self: *Nodes, node: usize, edge: usize) !void {
        const entry = self.nodes.getEntry(node);
        if (entry != null) {
            try entry.?.value_ptr.*.addEdge(edge);
        } else {
            const new = Node{ .id = node, .edges = .{ edge, 0, 0, 0 } };
            try self.nodes.put(node, new);
        }
    }

    pub fn get(self: *Nodes, node: usize) ?*const Node {
        const entry = self.nodes.getEntry(node);
        return if (entry != null) entry.?.value_ptr else null;
    }

    pub fn processLine(self: *Nodes, line: []const u8) !void {
        const dash: usize = std.mem.findPosLinear(u8, line, 0, "-").?;
        var comma: ?usize = std.mem.findPosLinear(u8, line, dash, ",");

        // find initial edge before optional comma
        const start: []const u8 = line[0..dash];
        const a = try std.fmt.parseInt(usize, start, 10);

        var end: []const u8 = line[dash + 1 .. (comma orelse line.len)];
        var b = try std.fmt.parseInt(usize, end, 10);

        // add initial edges
        try self.addEdge(a, b);
        try self.addEdge(b, a);

        // add any remaining edges after comma
        if (comma != null) {
            while (comma != null) {
                const next: ?usize = std.mem.findPosLinear(u8, line, comma.? + 1, ",");

                end = if (next != null) line[comma.? + 1 .. next.?] else line[comma.? + 1 ..];

                b = try std.fmt.parseInt(usize, end, 10);
                try self.addEdge(a, b);
                try self.addEdge(b, a);

                comma = next;
            }
        }
    }

    pub fn findCorners(self: Nodes) ![4]usize {
        var corners: [4]usize = @splat(0);
        var found: usize = 0;

        var iterator = self.nodes.iterator();
        while (iterator.next()) |entry| {
            const node = entry.value_ptr.*;

            if (node.corner()) {
                corners[found] = entry.value_ptr.*.id;
                found += 1;
            }
        }

        return if (found == 4) corners else AocError.NotEnoughCorners;
    }

    pub fn findCorner(self: Nodes) ?*const Node {
        var iterator = self.nodes.iterator();
        while (iterator.next()) |entry| {
            if (entry.value_ptr.*.definedEdges() == 2) {
                return entry.value_ptr;
            }
        }
        return null;
    }
};

pub fn solvePartOne(alloc: std.mem.Allocator, input: []const u8) !u64 {
    // search along square's main diagonal from corner
    var diagonal: std.ArrayList(usize) = .empty;
    defer diagonal.deinit(alloc);

    var nodes = try Nodes.parse(alloc, input);
    defer nodes.deinit();

    std.debug.print("parsed graph:\n", .{});
    var iterator = nodes.nodes.iterator();
    while (iterator.next()) |entry| {
        std.debug.print("  {any} => {any}\n", .{ entry.key_ptr.*, entry.value_ptr.* });
    }

    var next: ?*const Node = nodes.findCorner();
    try diagonal.append(alloc, next.?.id);

    var edgesSeen: std.AutoHashMap(usize, bool) = .init(alloc);
    defer edgesSeen.deinit();

    cornerSearch: while (next != null) {
        // === debug ===
        std.debug.print("===\n", .{});
        std.debug.print("current corner: {any}\n", .{next});
        std.debug.print("diagonals found: {any}\n", .{diagonal.items});
        std.debug.print("edges seen:\n", .{});
        var edgeIterator = edgesSeen.iterator();
        while (edgeIterator.next()) |entry| {
            std.debug.print("  {any} => {any}\n", .{ entry.key_ptr.*, entry.value_ptr.* });
        }
        // =============

        var branches: [2]usize = @splat(0);
        var branchesFound: usize = 0;

        // find unexplored branches
        for (next.?.edges) |edge| {
            if (edge == 0 or edgesSeen.contains(edge)) continue;
            branches[branchesFound] = edge;
            branchesFound += 1;
            if (branchesFound == 2) break;
        }

        std.debug.print("branches found: {any} ({any})\n", .{ branches, branchesFound });
        if (branchesFound == 0) break :cornerSearch;

        const a, const b = branches;
        try edgesSeen.put(next.?.id, true);
        next = null;

        // search for shared edge between a + b to next
        sharedEdgeSearch: for (nodes.get(a).?.edges) |edge| {
            if (edgesSeen.contains(edge)) continue;
            // const matching =
            //     std.mem.find(usize, &nodes.get(b).?.edges, edge) != null;
            const matching = for (nodes.get(b).?.edges) |candidate| {
                if (candidate == edge) break true;
            } else false;

            if (matching) {
                std.debug.print("found matching edge: {any}\n", .{edge});
                // don't revisit earlier edges
                try edgesSeen.put(a, true);
                try edgesSeen.put(b, true);
                // capture found corner on diagonal
                try diagonal.append(alloc, edge);
                // continue searching down square's diagonal
                next = nodes.get(edge);
                break :sharedEdgeSearch;
            }
        }
    }

    const solution = diagonal.items[diagonal.items.len / 2];

    std.debug.print("===\n", .{});
    std.debug.print("finished search!\n", .{});
    std.debug.print("result: {any} ({any})\n", .{ diagonal.items, solution });

    return solution;
}

pub fn main(init: std.process.Init) !void {
    const partOne = solvePartOne(init.gpa, aocInput);
    std.debug.print("part one: {any}\n", .{partOne});
}

test "parsing" {
    var nodes = try Nodes.parse(std.testing.allocator, aocExample);
    defer nodes.deinit();

    try std.testing.expectEqual(
        Node{ .id = 7, .edges = .{ 8, 5, 0, 0 } },
        nodes.get(7).?.*,
    );
}

test "example (part 1)" {
    const solution = try solvePartOne(std.testing.allocator, aocExample);
    try std.testing.expectEqual(6, solution);
}

test "example (part 2)" {
    try std.testing.expect(true);
}
