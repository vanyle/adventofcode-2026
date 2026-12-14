#include <chrono>
#include <iostream>
#include <span>
#include <sstream>
#include <string>
#include <queue>
#include <unordered_set>

using namespace std;


string Run(const string& input) {
  long int instructionsTotal = 1;
  unordered_set<int> seenIdx;
  auto ch = input.begin();
  
  while (ch < input.end()) {
    auto curr = ch;
    int col_nb = 0;
    while (*(curr ++) == '#') {
      col_nb ++;
    }
    curr = ch;
    int row_nb = 0;
    while (*curr == '#') {
      curr += col_nb + 1;
      row_nb ++;
    }
    int instructionsRegion = 0;
    ch += col_nb + 1;
    while (ch < curr) {
      if(*ch == '@') {
        queue<string::const_iterator> toVisit;
        toVisit.push(ch);
        int distance = 1;
        int batch = 1;
        while (!toVisit.empty()) {
          auto ptr = toVisit.front();
          auto ptrNext = ptr - 1;
          switch (*ptrNext) {
            case 'S' : {
              instructionsRegion += distance;
              distance = 0;
              break;
            }
            case '.' : {
              if (seenIdx.insert(ptrNext-input.begin()).second) {
                toVisit.push(ptrNext);
              }
            }
          }
          ptrNext = ptr + 1;
          switch (*ptrNext) {
            case 'S' : {
              instructionsRegion += distance;
              distance = 0;
              break;
            }
            case '.' : {
              if (seenIdx.insert(ptrNext-input.begin()).second) {
                toVisit.push(ptrNext);
              }
            }
          }
          ptrNext = ptr - col_nb - 1;
          switch (*ptrNext) {
            case 'S' : {
              instructionsRegion += distance;
              distance = 0;
              break;
            }
            case '.' : {
              if (seenIdx.insert(ptrNext-input.begin()).second) {
                toVisit.push(ptrNext);
              }
            }
          }
          ptrNext = ptr + col_nb + 1;
          switch (*ptrNext) {
            case 'S' : {
              instructionsRegion += distance;
              distance = 0;
              break;
            }
            case '.' : {
              if (seenIdx.insert(ptrNext-input.begin()).second) {
                toVisit.push(ptrNext);
              }
            }
          }
          if (distance == 0) {
            break;
          }
          toVisit.pop();
          if (!(-- batch)) {
            batch = toVisit.size();
            distance ++;
          }
        }
      }
      ch ++;
    }
    instructionsTotal *= instructionsRegion;
    ch ++;
  }
  return to_string(instructionsTotal);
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
