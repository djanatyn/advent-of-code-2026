const std = @import("std");

const input = @embedFile("input01.txt");
const example = @embedFile("example01.txt");

pub fn main(init: std.process.Init) !void {
    std.debug.print("howdy!");

    var map: std.AutoHashMap(u32, u32) = .init(init.fba);
    defer map.deinit();

    var lines = std.mem.splitAny(u8, input, "\n");
    while (lines.next()) |line| {
        const id = try std.fmt.parseInt(u32, line);
        std.debug.print("{s}\n", .{id});
    }
    // TODO: build frequency table
    // TODO: build top 3 list
    // TODO: calculate product
}

test "example (part 1)" {
    try std.testing.expect(true);
    var lines = std.mem.splitAny(u8, input, "\n");
    while (lines.next()) |line| {
        std.debug.print("{s}\n", .{line});
    }
}

test "example (part 2)" {
    try std.testing.expect(true);
}
