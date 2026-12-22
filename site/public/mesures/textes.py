compte = {}
for n in range(600000):
    mot = f"mot{n % 1000}"
    if mot in compte:
        compte[mot] = compte[mot] + 1
    else:
        compte[mot] = 1
print(len(compte), compte["mot42"])
