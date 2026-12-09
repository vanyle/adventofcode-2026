#include <chrono>
#include <iostream>
#include <span>
#include <sstream>
#include <string>
#include <queue>


using namespace std;


string Run(const string& input) {
  array<array<uint16_t, 4>, 2048> neighbors {};
  array<uint16_t, 2048> seenNumbers {};
  uint16_t readNumber = 0;
  uint16_t originNumber = 0;
  uint16_t originNumberIdx = 0;
  for (auto ch = input.begin(); ch <= input.end(); ch++) {
    switch (*ch) {
      case '-': {
        originNumber = readNumber;
        readNumber = 0;
        originNumberIdx = -1;
        while (neighbors[originNumber][++originNumberIdx]) {}
        break;
      }
      case ',':
      case '\n' : 
      case 0 : {
        neighbors[originNumber][originNumberIdx++] = readNumber;
        int8_t idx = -1;
        while (neighbors[readNumber][++idx]) {}
        neighbors[readNumber][idx] = originNumber;
        readNumber = 0;
        break;
      }
      default: {
        readNumber = readNumber*10 + (*ch-'0');
      }
    }
  }
  queue<uint16_t> toVisit;
  for (int i = 0; i < 2048; i ++) {
    if (neighbors[i][0] && !neighbors[i][3]) {
      seenNumbers[i] = 1;
      toVisit.push(i);
    }
  }
  while (toVisit.size() > 1) {
    array<uint16_t, 4>& number = neighbors[toVisit.front()];
    toVisit.pop();
    for (int i = 0; i < 4; i ++) {
      if (!seenNumbers[number[i]]++) {
        toVisit.push(number[i]);
      }
    }
  }
  return to_string(toVisit.front());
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
