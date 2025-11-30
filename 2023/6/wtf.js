let string = "abcdefabcdef"

let res1 = string.split(/a/gm)
let res2 = string.split(/(?:a)/gm)
console.log(res1)
console.log(res2)