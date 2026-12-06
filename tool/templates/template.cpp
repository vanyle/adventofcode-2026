#include <chrono>
#include <iostream>
#include <span>
#include <sstream>
#include <string>


using namespace std;


string Run(const string& input) {
  // Your code goes here
  istringstream iss(input);
  for (string line; getline(iss, line);) {
  }
  return "";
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
