const std = @import("std");
const input = @embedFile("input01.txt");

pub fn main(init: std.process.Init) !void {
    std.debug.print("howdy!");
    var map: std.AutoHashMap(u32, u32) = .init(init.fba);
    defer map.deinit();

    var lines = std.mem.splitAny(u8, input, "\n");
    while (lines.next()) |line| {
        const id = try std.fmt.parseInt(u32, line);
        std.debug.print("{s}\n", .{id});
    }
    // TODO: build top 3 list
    // TODO: calculate product
}

test "example (part 1)" {
    try std.testing.expect(true);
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

    var map: std.AutoHashMap(u32, u32) = .init(std.testing.allocator);
    defer map.deinit();

    var lines = std.mem.splitAny(u8, example, "\n");
    while (lines.next()) |line| {
        const id = try std.fmt.parseInt(u32, line, 10);

        const result = try map.getOrPut(id);
        result.value_ptr.* = if (result.found_existing) result.value_ptr.* + 1 else 1;
    }

    const TOP_N = 3;
    var top_candidates = [TOP_N]struct { u32, u32 }{
        .{ std.math.maxInt(u32), 0 },
        .{ std.math.maxInt(u32), 0 },
        .{ std.math.maxInt(u32), 0 },
    };

    var iterator = map.iterator();
    while (iterator.next()) |entry| {
        const new_id = entry.key_ptr.*;
        const new_frequency = entry.value_ptr.*;

        // compare entry frequency with TOP_N seen frequencies
        var pos: usize = 0;
        while (pos < TOP_N) {
            _, const top_frequency = top_candidates[pos];
            if (new_frequency >= top_frequency) {
                break; // new top frequency
            } else {
                pos += 1;
            }
        }

        // replace top frequency entry if needed
        if (pos + 1 <= TOP_N) {
            var old_id, var old_frequency = top_candidates[pos];
            top_candidates[pos] = .{ new_id, new_frequency };

            // bump remaining entries as needed
            pos += 1;
            while (pos > TOP_N) {
                const next_id, const next_frequency = top_candidates[pos];
                top_candidates[pos] = .{ old_id, old_frequency };
                old_id, old_frequency = .{ next_id, next_frequency };
                pos += 1;
            }
        }
    }

    const expected = .{ .{ 57, 6 }, .{ 43, 5 }, .{ 78, 3 } };
    // std.testing.expect(try std.mem.eql(struct { u32, u32 }, &top_candidates, &expected));

    for (expected, 0..) |entry, idx| {
        const expected_key, const expected_value = entry;
        const test_key, const test_value = top_candidates[idx];

        std.testing.expect(expected_key == test_key);
        std.testing.expect(expected_value == test_value);
    }

    std.debug.print("{any}\n", .{top_candidates});
}

test "example (part 2)" {
    try std.testing.expect(true);
}
