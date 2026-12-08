#include <chrono>
#include <iostream>
#include <span>
#include <sstream>
#include <string>


using namespace std;


string Run(const string& input) {
  array<char, 2048> passwordGenerator {};
  int i = 6;
  int pgLength = 0;
  while (input[i] != '\n') {
    passwordGenerator[pgLength++] = input[i++];
  }
  i += 17;
  uint16_t startPassword = 0;
  while (input[i] != '\n') {
    startPassword = startPassword * 10 + input[i++] - '0';
  }
  i += 18;
  uint16_t lengthPassword = 0;
  while (input[i] != 0) {
    lengthPassword = lengthPassword * 10 + input[i++] - '0';
  }
  uint16_t requiredLength = startPassword + lengthPassword;
  int step = 1;
  while (pgLength < requiredLength) {
    int limit = step - 2;
    for (i = 2 * (step - 1); i > limit; i --) {
      passwordGenerator[pgLength++] = passwordGenerator[i];
    }
    step ++;
  }
  return string(passwordGenerator.data() + startPassword - 1, lengthPassword);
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
