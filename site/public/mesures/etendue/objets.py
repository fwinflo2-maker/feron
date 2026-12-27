# Des objets avec des méthodes, rangés les uns dans les autres.
class Point:
    def __init__(self, x, y):
        self.x = x
        self.y = y

    def deplacer(self, dx, dy):
        self.x = self.x + dx
        self.y = self.y + dy
        return self

class Segment:
    def __init__(self, a, b):
        self.a = a
        self.b = b

    def largeur(self):
        return self.b.x - self.a.x

segments = []
for n in range(40000):
    segments.append(Segment(Point(n, 0), Point(n * 2, 5)))
total = 0
for s in segments:
    s.a.deplacer(1, 1)
    s.b.deplacer(3, 1).deplacer(1, 0)
    total = total + s.largeur() + s.b.y
print(len(segments), total)
