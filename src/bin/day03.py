with open('input/day03.txt') as input:
    grid = input.readlines()
    squares = 0

    for i in range(len(grid) - 1):
        for j in range(len(grid[i]) - 1):
            if grid[i][j] == "#":
                for k in range(j + 1, len(grid[i])):
                    x = k - j
                    if i + x < len(grid) and grid[i][k] == "#" and grid[i + x][j] == "#" and grid[i + x][k] == "#":
                        squares += 1

    print(squares)
