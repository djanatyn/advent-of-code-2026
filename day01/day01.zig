const std = @import("std");
const aoc_input = @embedFile("input01.txt");

const example =
    \\57
    \\57
    \\55
    \\57
    \\76
    \\78
    \\57
    \\45
    \\43
    \\78
    \\43
    \\76
    \\43
    \\78
    \\57
    \\45
    \\57
    \\76
    \\43
    \\43
    \\76
;

const Problem = enum {
    Part1,
    Part2,
};

fn solve(alloc: std.mem.Allocator, input: []const u8, part: Problem) !u64 {
    // create hashmap for tracking id frequency
    var map: std.AutoHashMap(u64, u64) = .init(alloc);
    defer map.deinit();

    // read input as slices
    var lines = std.mem.splitAny(u8, input, "\n");
    while (lines.next()) |line| {
        // skip empty lines
        const trimmed = std.mem.trim(u8, line, "\n");
        if (trimmed.len == 0) continue;

        const id = try std.fmt.parseInt(u64, trimmed, 10);
        const result = try map.getOrPut(id);
        result.value_ptr.* = if (result.found_existing) result.value_ptr.* + 1 else 1;
    }

    // pick an initial frequency that will always lose
    const TOP_N = 3;
    const initial_frequency: u64 = switch (part) {
        Problem.Part1 => 0,
        Problem.Part2 => std.math.maxInt(u64),
    };
    // { id, frequency }
    var top_ids = [TOP_N]struct { u64, u64 }{
        .{ 0, initial_frequency },
        .{ 0, initial_frequency },
        .{ 0, initial_frequency },
    };

    var iterator = map.iterator();
    while (iterator.next()) |entry| {
        const new_id, const new_frequency = .{ entry.key_ptr.*, entry.value_ptr.* };
        // compare entry frequency with TOP_N seen frequencies
        var pos: usize = 0;
        while (pos < TOP_N) {
            _, const top_frequency = top_ids[pos];

            const update_condition: bool = switch (part) {
                Problem.Part1 => new_frequency >= top_frequency,
                Problem.Part2 => new_frequency <= top_frequency,
            };

            if (update_condition) {
                break; // new top frequency
            } else {
                pos += 1;
            }
        }

        // update top list
        if (pos < TOP_N) {
            var shift: usize = TOP_N - 1;
            while (shift > pos) : (shift -= 1) {
                top_ids[shift] = top_ids[shift - 1];
            }
            top_ids[pos] = .{ new_id, new_frequency };
        }
    }

    // calculate product of top IDs (assuming we found them all)
    var product: u64 = 1;
    for (top_ids) |top| {
        const id, _ = top;
        product *= id;
    }

    return product;
}

pub fn main(init: std.process.Init) !void {
    const part1 = try solve(init.gpa, aoc_input, Problem.Part1);
    const part2 = try solve(init.gpa, aoc_input, Problem.Part2);

    std.debug.print("part 1: {d}\n", .{part1});
    std.debug.print("part 2: {d}\n", .{part2});
}

test "example (part 1)" {
    const solution = try solve(std.testing.allocator, example, Problem.Part1);
    try std.testing.expectEqual(186276, solution);
}

test "example (part 2)" {
    const solution = try solve(std.testing.allocator, example, Problem.Part2);
    try std.testing.expectEqual(193050, solution);
}
