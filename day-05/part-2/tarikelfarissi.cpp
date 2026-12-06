#include <chrono>
#include <iostream>
#include <span>
#include <sstream>
#include <string>
#include <ranges>
#include <functional>
#include <unordered_set>
#include <queue>

using namespace std;


string Run(const string& input) {
  // First Step = Parsing
  //  returnType (*pointerName)(parameterType1, parameterType2, ...); 
  array<function<int(int)>, 10> funcs;
  funcs[9] = [](int x) -> int { return x;};
  uint8_t count = 0;
  for (auto ch = input.begin()+1; ch < input.end(); ch++) {
    switch (*ch) {
      case '*': {
        ch ++;
        int mult = *ch - '0';
        funcs[count++] = [mult](int x) -> int { return x * mult;};
        ch += 3;
        break;
      }
      case '/': {
        ch ++;
        int div = *ch - '0';
        funcs[count++] = [div](int x) -> int { return x / div;};
        ch += 3;
        break;
      }
      case 'b': {
        funcs[count++] = [](int x) -> int { return x / 10;};
        ch += 6;
        break;
      }
      case 'o': {
        funcs[count++] = [](int x) -> int {
          int newX = 0;
          int factor = 1;
          while (x > 0) {
            int remaining = x & static_cast<int>(7);
            x >>= 3;
            newX += factor * remaining;
            factor *= 10;
          }
          return newX;
        };
        ch += 5;
        break;
      }
      //add parsing step (add or replace)
      default: {
        if (*(ch + 1) == ']') {
          int print = *ch - '0';
          funcs[count++] = [print](int x) -> int { return x * 10 + print;};
        }
        else {
          int origin = *ch - '0';
          ch += 3;
          int destination = *ch - '0';
          funcs[count++] = [origin, destination](int x) -> int {
            if (x == 0) return origin == 0 ? origin: destination;
            int newX = 0;
            int factor = 1;
            while (x > 0) {
              int remaining = (x % 10);
              newX += factor * (remaining == origin ? destination : remaining);
              factor *= 10;
              x /= 10;
            }
            return newX;
          };
        }
        ch += 3;
      }
    }
  }
  int sum = 0;
  unordered_set<int> mem;
  queue<int> toVisit;
  toVisit.push(0);
  while(!toVisit.empty()){
    int curr = toVisit.front();
    toVisit.pop();
    for (auto& op : funcs) {
      int result = op(curr);
      if(result < 10000 && mem.insert(result).second) {
        toVisit.push(result);
        sum += result;
      }
    }
  }
  return to_string(sum);
}

int main(int argc, char* argv[]) {
  if (argc < 2) {
    cout << "Missing one argument" << endl;
    exit(1);
  }
  auto args = span(argv, static_cast<size_t>(argc));

  auto start = chrono::high_resolution_clock::now();
  auto answer = Run(args[1]);
  auto end = chrono::high_resolution_clock::now();

  cout << "_duration:"
            << chrono::duration<float, milli>(end - start).count()
            << "\n";

  cout << answer << "\n";
  return 0;
}
