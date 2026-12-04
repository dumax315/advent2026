const data = document.body.innerText.split("\n").map(x => x.split(""));
let res = 0;
for (let row = 0; row < data.length; row++) {
    for (let col = 0; col < data[0].length; col++) {
        if (data[row][col] != "#") {
            continue;
        }
        for (let len = 1; len < Math.min(data.length - row, data[0].length - col); len++) {
            if (data[row + len][col] == "#" && data[row][col + len] == "#" && data[row + len][col + len] == "#") {
                res++;
            }
        }
    }
    console.log(`row = ${row}`);
}
console.log(res);
