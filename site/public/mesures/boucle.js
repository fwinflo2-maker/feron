let total = 0;
for (let n = 0; n < 3000000; n++) {
  if (n % 3 === 0) {
    total = total + n;
  }
}
console.log(total);
